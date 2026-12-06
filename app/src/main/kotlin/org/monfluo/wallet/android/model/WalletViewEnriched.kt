package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.Balance
import org.monfluo.wallet.lib.data.WalletView

data class WalletViewEnriched internal constructor(
    private val inner: WalletView,
    val accounts: List<AccountViewEnriched>,
    val enotes: List<EnoteViewEnriched>,
    val transactions: List<TransactionViewEnriched>,
) {
    val currentHeight: Int? get() = inner.currentHeight
    val restoreHeight: Int? get() = inner.restoreHeight
    val adjustedRestoreHeight: Int? get() = inner.adjustedRestoreHeight

    val balance: Balance =
        accounts
            .let { accounts ->
                Balance(
                    total = accounts.sumOf { it.balance.total },
                    unlocked = accounts.sumOf { it.balance.unlocked },
                    pending = accounts.sumOf { it.balance.pending },
                    frozen = accounts.sumOf { it.balance.frozen },
                )
            }
}
