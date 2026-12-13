package org.monfluo.wallet.android.util.component

import android.os.Bundle
import android.view.WindowManager
import androidx.appcompat.app.AppCompatActivity
import org.monfluo.wallet.android.util.PreferenceUtils
import timber.log.Timber

abstract class ActivityBase : AppCompatActivity() {
    protected inline fun <reified T> intentExtraOrNull(key: String): T? =
        intent.extras?.takeIf { it.containsKey(key) }?.get(key) as? T

    protected inline fun <reified T> requireExtraOrFinish(key: String): T? {
        val value = intentExtraOrNull<T>(key)
        if (value == null) {
            Timber.e("Extra $key is missing or has the wrong type in intent")
            finish()
        }
        return value
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Timber.d("Activity ${javaClass.simpleName} is being created")
    }

    override fun onStart() {
        super.onStart()
        Timber.d("Activity ${javaClass.simpleName} is being started")
    }

    override fun onResume() {
        super.onResume()
        Timber.d("Activity ${javaClass.simpleName} is being resumed")
        if (PreferenceUtils.isSecureFlagEnabled(applicationContext)) {
            Timber.d("Adding FLAG_SECURE to window")
            window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        } else {
            Timber.d("Clearing FLAG_SECURE from window")
            window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        }
    }

    override fun onPause() {
        super.onPause()
        Timber.d("Activity ${javaClass.simpleName} is being paused")
    }

    override fun onStop() {
        super.onStop()
        Timber.d("Activity ${javaClass.simpleName} is being stopped")
    }

    override fun onDestroy() {
        super.onDestroy()
        Timber.d("Activity ${javaClass.simpleName} is being destroyed")
    }
}
