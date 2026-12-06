package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.AccountView
import org.monfluo.wallet.lib.data.Balance

data class AccountViewEnriched internal constructor(
    private val inner: AccountView,
    val addresses: List<AddressViewEnriched>,
    val label: String?,
) {
    val accountIndex: Int get() = inner.accountIndex

    val balance: Balance =
        addresses
            .let { addresses ->
                Balance(
                    total = addresses.sumOf { it.balance.total },
                    unlocked = addresses.sumOf { it.balance.unlocked },
                    pending = addresses.sumOf { it.balance.pending },
                    frozen = addresses.sumOf { it.balance.frozen },
                )
            }
}
