package org.monfluo.wallet.android.activity

import android.os.Bundle
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.ImageView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat.Type.displayCutout
import androidx.core.view.WindowInsetsCompat.Type.systemBars
import androidx.core.view.updatePadding
import org.monfluo.wallet.android.R
import org.monfluo.wallet.android.util.Constants
import org.monfluo.wallet.android.util.component.ActivityMonero
import kotlin.math.max

class ActivityAccountDetails : ActivityMonero() {
    private var accountIndex: Int = -1
    private lateinit var layoutView: View
    private lateinit var backImageView: ImageView

    private lateinit var accountNameEditText: EditText
    private lateinit var saveAccountButton: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        accountIndex = requireExtraOrFinish(Constants.EXTRA_ACCOUNT_INDEX) ?: return
        setContentView(R.layout.activity_account_details)

        layoutView = findViewById(R.id.activity_account_details_view)
        backImageView = findViewById(R.id.back_imageview)
        accountNameEditText = findViewById(R.id.account_name_edittext)
        saveAccountButton = findViewById(R.id.save_account_button)

        bindWindowInsetsListener()
        bindListeners()
    }

    private fun bindWindowInsetsListener() {
        ViewCompat.setOnApplyWindowInsetsListener(layoutView) { _, insetsCompat ->
            val insets = insetsCompat.getInsets(systemBars() or displayCutout())
            layoutView.updatePadding(
                left = max(resources.getDimensionPixelOffset(R.dimen.padding_big), insets.left),
                top = max(resources.getDimensionPixelOffset(R.dimen.padding_big), insets.top),
                right = max(resources.getDimensionPixelOffset(R.dimen.padding_big), insets.right),
                bottom = max(resources.getDimensionPixelOffset(R.dimen.padding_big), insets.bottom),
            )
            return@setOnApplyWindowInsetsListener insetsCompat
        }
    }

    private fun bindListeners() {
        backImageView.setOnClickListener {
            finish()
        }
        saveAccountButton.setOnClickListener {
            finish()
        }
    }
}
