package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.AddressView
import org.monfluo.wallet.lib.data.Balance

data class AddressViewEnriched internal constructor(
    private val inner: AddressView,
    val used: Boolean,
    val balance: Balance,
    val label: String?,
) {
    val accountIndex: Int get() = inner.accountIndex
    val addressIndex: Int get() = inner.addressIndex
    val value: String get() = inner.value
}
