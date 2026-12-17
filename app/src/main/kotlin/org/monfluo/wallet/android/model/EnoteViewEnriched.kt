package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.EnoteId
import org.monfluo.wallet.lib.data.EnoteView
import org.monfluo.wallet.lib.data.MoneroBytes

data class EnoteViewEnriched internal constructor(
    private val inner: EnoteView,
    val address: String,
    val isFrozen: Boolean,
) {
    val id: EnoteId get() = inner.id
    val accountIndex: Int get() = inner.accountIndex
    val addressIndex: Int get() = inner.addressIndex
    val amount: Long get() = inner.amount
    val isSpent: Boolean get() = inner.isSpent
    val isUnlocked: Boolean get() = inner.isUnlocked
    val globalOutputIndex: Long get() = inner.globalOutputIndex
    val publicKey: MoneroBytes get() = inner.publicKey
}
