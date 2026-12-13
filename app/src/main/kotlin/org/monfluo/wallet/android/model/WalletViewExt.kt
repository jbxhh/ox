package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.Balance
import org.monfluo.wallet.lib.data.EnoteId
import org.monfluo.wallet.lib.data.MoneroBytes
import org.monfluo.wallet.lib.data.WalletView

private class AddressAccumulator {
    var used: Boolean = false
    var total: Long = 0
    var unlocked: Long = 0
    var pending: Long = 0
    var frozen: Long = 0

    fun balance(): Balance =
        Balance(
            total = total,
            unlocked = unlocked,
            pending = pending,
            frozen = frozen,
        )
}

fun WalletView.enrich(
    frozenEnotes: Set<EnoteId>,
    accountLabels: Map<Int, String>,
    addressLabels: Map<Pair<Int, Int>, String>,
    transactionDescriptions: Map<MoneroBytes, String>,
): WalletViewEnriched {
    val accumulators = HashMap<Pair<Int, Int>, AddressAccumulator>()
    for (enote in enotes) {
        val accumulator = accumulators.getOrPut(enote.accountIndex to enote.addressIndex, ::AddressAccumulator)
        accumulator.used = true
        if (enote.isSpent) {
            continue
        }
        accumulator.total += enote.amount
        when {
            enote.id in frozenEnotes -> accumulator.frozen += enote.amount
            !enote.isUnlocked -> accumulator.pending += enote.amount
            else -> accumulator.unlocked += enote.amount
        }
    }
    val enrichedAccounts =
        accounts.map { account ->
            AccountViewEnriched(
                inner = account,
                addresses =
                    account.addresses.map { address ->
                        val accumulator = accumulators[address.accountIndex to address.addressIndex]
                        AddressViewEnriched(
                            inner = address,
                            used = accumulator?.used == true,
                            balance = accumulator?.balance() ?: Balance(total = 0, unlocked = 0, pending = 0, frozen = 0),
                            label = addressLabels[address.accountIndex to address.addressIndex],
                        )
                    },
                label = accountLabels[account.accountIndex],
            )
        }
    val enrichedEnotes =
        enotes.map { enote ->
            EnoteViewEnriched(
                inner = enote,
                address = enrichedAccounts[enote.accountIndex].addresses[enote.addressIndex].value,
                isFrozen = enote.id in frozenEnotes,
            )
        }
    val coinbaseTransactionHashes = enotes.filter { it.isCoinbase }.map { it.id.transactionHash }.toSet()
    val enrichedTransactions =
        transactions.map { transaction ->
            TransactionViewEnriched(
                inner = transaction,
                isCoinbase = transaction.transactionHash in coinbaseTransactionHashes,
                description = transactionDescriptions[transaction.transactionHash],
            )
        }
    return WalletViewEnriched(
        inner = this,
        accounts = enrichedAccounts,
        enotes = enrichedEnotes,
        transactions = enrichedTransactions,
    )
}
