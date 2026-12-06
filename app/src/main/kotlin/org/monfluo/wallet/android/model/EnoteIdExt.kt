package org.monfluo.wallet.android.model

import org.monfluo.wallet.lib.data.EnoteId
import org.monfluo.wallet.lib.data.MoneroBytes

// the wire format used to pass enote ids between activities, "<transaction hash>:<output index>"
fun EnoteId.toKey(): String = "$transactionHash:$outputIndex"

fun enoteIdFromKey(key: String): EnoteId? {
    val separator = key.indexOf(':')
    if (separator == -1) {
        return null
    }
    val transactionHash = key.substring(0, separator)
    if (transactionHash.length != MoneroBytes.HEX_LENGTH) {
        return null
    }
    val hash =
        ByteArray(MoneroBytes.SIZE) { index ->
            val high = transactionHash[index * 2].digitToIntOrNull(16) ?: return null
            val low = transactionHash[index * 2 + 1].digitToIntOrNull(16) ?: return null
            ((high shl 4) or low).toByte()
        }
    val outputIndex = key.substring(separator + 1).toLongOrNull() ?: return null
    return EnoteId(MoneroBytes(hash), outputIndex)
}
