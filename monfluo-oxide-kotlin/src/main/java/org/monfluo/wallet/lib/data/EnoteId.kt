package org.monfluo.wallet.lib.data

data class EnoteId(
    val transactionHash: MoneroBytes,
    val outputIndex: Long,
)
