package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.EnoteId
import org.monfluo.wallet.lib.data.EnoteView

data class EnoteViewEnriched internal constructor(
    private val inner: EnoteView,
    val address: String,
    val isFrozen: Boolean,
) {
    val id: EnoteId get() = inner.id
    val accountIndex: Int get() = inner.accountIndex
    val addressIndex: Int get() = inner.addressIndex
    val amount: Long get() = inner.amount
    val isCoinbase: Boolean get() = inner.isCoinbase
    val isSpent: Boolean get() = inner.isSpent
    val isUnlocked: Boolean get() = inner.isUnlocked
    val height: Int? get() = inner.height
    val globalOutputIndex: Long get() = inner.globalOutputIndex
    val publicKey: String get() = inner.publicKey
}
