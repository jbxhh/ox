package org.monfluo.wallet.android.activity

import android.app.AlertDialog
import android.os.Bundle
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.ImageView
import android.widget.Toast
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat.Type.displayCutout
import androidx.core.view.WindowInsetsCompat.Type.systemBars
import androidx.core.view.updatePadding
import org.monfluo.wallet.android.R
import org.monfluo.wallet.android.util.Constants
import org.monfluo.wallet.android.util.Helper
import org.monfluo.wallet.android.util.component.ActivityBase
import org.monfluo.wallet.lib.Monfluo
import kotlin.math.max

class ActivityWalletDetails : ActivityBase() {
    private lateinit var walletId: String
    private lateinit var walletName: String
    private lateinit var layoutView: View
    private lateinit var backImageView: ImageView

    private lateinit var walletNameEditText: EditText
    private lateinit var deleteButton: Button
    private lateinit var doneButton: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        walletId = requireExtraOrFinish(Constants.EXTRA_WALLET_ID) ?: return
        walletName = requireExtraOrFinish(Constants.EXTRA_WALLET_NAME) ?: return
        setContentView(R.layout.activity_wallet_details)

        layoutView = findViewById(R.id.activity_wallet_details_layout)
        backImageView = findViewById(R.id.back_imageview)
        walletNameEditText = findViewById(R.id.wallet_name_edittext)
        doneButton = findViewById(R.id.done_editing_button)
        deleteButton = findViewById(R.id.delete_node_button)

        walletNameEditText.setText(walletName)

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
        doneButton.setOnClickListener {
            val newWalletName = walletNameEditText.text.toString().trim()
            if (newWalletName.isBlank()) {
                Toast.makeText(this, getString(R.string.toast_blank_wallet_name), Toast.LENGTH_SHORT).show()
                return@setOnClickListener
            }
            if (walletName != newWalletName) {
                Monfluo.renameWallet(Helper.getWalletRoot(this).absolutePath, walletId, newWalletName)
            }
            finish()
        }
        deleteButton.setOnClickListener {
            AlertDialog
                .Builder(this)
                .setTitle(getString(R.string.dialog_delete_wallet_title))
                .setMessage(getString(R.string.dialog_delete_wallet_message))
                .setPositiveButton(getString(R.string.dialog_delete_wallet_action_yes)) { _, _ ->
                    Monfluo.deleteWallet(Helper.getWalletRoot(this).absolutePath, walletId)
                    finish()
                }.setNegativeButton(getString(R.string.dialog_delete_wallet_action_no), null)
                .create()
                .show()
        }
    }
}
