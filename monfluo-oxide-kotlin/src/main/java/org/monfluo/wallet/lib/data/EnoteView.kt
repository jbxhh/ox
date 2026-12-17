package org.monfluo.wallet.lib.data

data class EnoteView(
    val id: EnoteId,
    val accountIndex: Int,
    val addressIndex: Int,
    val amount: Long,
    val isSpent: Boolean,
    val isUnlocked: Boolean,
    val globalOutputIndex: Long,
    val publicKey: MoneroBytes,
)
