package org.monfluo.wallet.lib.data

sealed class EnoteFilter {
    data object All : EnoteFilter()

    data class Only(
        val ids: Set<EnoteId>,
    ) : EnoteFilter()

    data class Except(
        val ids: Set<EnoteId>,
    ) : EnoteFilter()
}
