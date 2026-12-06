package org.monfluo.wallet.android.activity

import android.content.Intent
import android.os.Bundle
import android.view.View
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.Toast
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat.Type.displayCutout
import androidx.core.view.WindowInsetsCompat.Type.systemBars
import androidx.core.view.updatePadding
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import org.monfluo.wallet.android.R
import org.monfluo.wallet.android.adapter.AdapterAccount
import org.monfluo.wallet.android.model.AccountViewEnriched
import org.monfluo.wallet.android.service.wallet.WalletService
import org.monfluo.wallet.android.service.wallet.WalletWithData
import org.monfluo.wallet.android.util.Constants
import org.monfluo.wallet.android.util.component.ActivityMonero
import kotlin.math.max

class ActivityAccountList : ActivityMonero() {
    private lateinit var layoutView: View
    private lateinit var backImageView: ImageView

    private lateinit var addAccountImageButton: ImageButton

    private lateinit var adapterRecyclerView: RecyclerView

    private val adapterAccount: AdapterAccount =
        AdapterAccount(
            listOf(),
            0,
            object : AdapterAccount.Listener {
                override fun onAccountSelected(
                    self: AdapterAccount,
                    account: AccountViewEnriched,
                ) {
                    self.setSelectedAccountIndex(account.accountIndex)
                    walletService?.setAccount(account.accountIndex)
                }

                override fun onAccountEditClicked(
                    self: AdapterAccount,
                    account: AccountViewEnriched,
                ) {
                    startActivity(
                        Intent(this@ActivityAccountList, ActivityAccountDetails::class.java).apply {
                            putExtra(Constants.EXTRA_ACCOUNT_INDEX, account.accountIndex)
                        },
                    )
                }
            },
        )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_account_list)

        layoutView = findViewById(R.id.accounts_activity_view)
        backImageView = findViewById(R.id.back_imageview)
        addAccountImageButton = findViewById(R.id.add_account_imageview)
        adapterRecyclerView = findViewById(R.id.accounts_recyclerview)

        adapterRecyclerView.layoutManager = LinearLayoutManager(this)
        adapterRecyclerView.adapter = adapterAccount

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
        backImageView.setOnClickListener { finish() }
        addAccountImageButton.setOnClickListener {
            walletService?.createAccount()
        }
    }

    override fun onWalletServiceConnected(walletService: WalletService) {
        walletService.getWalletOrLog()?.let { walletWithData ->
            updateAccounts(walletWithData)
        }
    }

    override fun onWalletUpdated(
        walletWithData: WalletWithData,
    ) {
        runOnUiThread {
            updateAccounts(walletWithData)
        }
    }

    private fun updateAccounts(walletWithData: WalletWithData) {
        adapterAccount.setAccounts(walletWithData.walletView.accounts.reversed())
        adapterAccount.setSelectedAccountIndex(walletWithData.wallet.currentAccountIndex)
    }

    override fun onAccountCreated() {
        runOnUiThread {
            Toast.makeText(this, getText(R.string.toast_new_account_created), Toast.LENGTH_SHORT).show()
        }
    }

    override fun onAccountSet(index: Int) {
        runOnUiThread {
            Toast.makeText(this, getString(R.string.toast_account_selected, index), Toast.LENGTH_SHORT).show()
        }
    }
}
