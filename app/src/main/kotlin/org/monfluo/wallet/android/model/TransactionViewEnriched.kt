package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.AddressIndexView
import org.monfluo.wallet.lib.data.MoneroBytes
import org.monfluo.wallet.lib.data.TransactionBlockInfo
import org.monfluo.wallet.lib.data.TransactionDirection
import org.monfluo.wallet.lib.data.TransactionView
import org.monfluo.wallet.lib.data.TransactionViewInput
import org.monfluo.wallet.lib.data.TransactionViewSpend

data class TransactionViewEnriched internal constructor(
    private val inner: TransactionView,
    val description: String?,
) {
    val transactionHash: MoneroBytes get() = inner.transactionHash
    val timestamp: Long get() = inner.timestamp
    val fee: Long get() = inner.fee
    val confirmations: Int get() = inner.confirmations
    val requiredConfirmations: Int get() = inner.requiredConfirmations
    val isCoinbase: Boolean get() = inner.isCoinbase
    val blockInfo: TransactionBlockInfo? get() = inner.blockInfo
    val inputs: List<TransactionViewInput> get() = inner.inputs
    val spends: List<TransactionViewSpend> get() = inner.spends
    val spentAddressIndices: List<AddressIndexView> get() = inner.spentAddressIndices
    val outgoingViewKey: MoneroBytes? get() = inner.outgoingViewKey
    val direction: TransactionDirection get() = inner.direction
    val nonChangeSpends: List<TransactionViewSpend> get() = inner.nonChangeSpends
    val inputAmount: Long get() = inner.inputAmount
    val nonChangeSpendAmount: Long get() = inner.nonChangeSpendAmount
    val spendAmount: Long get() = inner.spendAmount
}
