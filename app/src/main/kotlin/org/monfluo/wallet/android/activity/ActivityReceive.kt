package org.monfluo.wallet.android.activity

import android.content.Intent
import android.os.Bundle
import android.view.View
import android.widget.ImageButton
import android.widget.ImageView
import androidx.activity.viewModels
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat.Type.displayCutout
import androidx.core.view.WindowInsetsCompat.Type.systemBars
import androidx.core.view.updatePadding
import androidx.lifecycle.MutableLiveData
import androidx.lifecycle.ViewModel
import androidx.recyclerview.widget.LinearLayoutManager
import androidx.recyclerview.widget.RecyclerView
import org.monfluo.wallet.android.R
import org.monfluo.wallet.android.adapter.AdapterAddress
import org.monfluo.wallet.android.adapter.AdapterAddress.AdapterAddressListener
import org.monfluo.wallet.android.model.AddressViewEnriched
import org.monfluo.wallet.android.model.WalletViewEnriched
import org.monfluo.wallet.android.service.wallet.WalletService
import org.monfluo.wallet.android.service.wallet.WalletWithData
import org.monfluo.wallet.android.util.Constants
import org.monfluo.wallet.android.util.Helper.clipBoardCopy
import org.monfluo.wallet.android.util.PreferenceUtils
import org.monfluo.wallet.android.util.component.ActivityMonero
import kotlin.math.max

class ActivityReceive : ActivityMonero() {
    private val viewModel: ReceiveViewModel by viewModels()

    private lateinit var layoutView: View
    private lateinit var backImageView: ImageView
    private lateinit var goToAccountListImageView: ImageView

    private lateinit var freshAddressImageView: ImageButton
    private lateinit var createPaymentQrCodeImageView: ImageButton
    private lateinit var recyclerView: RecyclerView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_receive)

        layoutView = findViewById(R.id.receive_activity_view)
        backImageView = findViewById(R.id.back_imageview)
        goToAccountListImageView = findViewById(R.id.go_to_account_list_imageview)
        freshAddressImageView = findViewById(R.id.fresh_address_imageview)
        createPaymentQrCodeImageView = findViewById(R.id.create_payment_qr_code_imageview)
        recyclerView = findViewById(R.id.address_list_recyclerview)

        bindWindowInsetsListener()
        bindListeners()
        bindObservers()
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
        goToAccountListImageView.setOnClickListener {
            startActivity(Intent(this, ActivityAccountList::class.java))
        }
        freshAddressImageView.setOnClickListener {
            walletService?.let { walletService ->
                walletService.getWalletOrLog()?.let { walletWithData ->
                    walletService.generateNewAddress(walletWithData.wallet.currentAccountIndex)
                }
            }
        }
        createPaymentQrCodeImageView.setOnClickListener {
            val addressIndex = viewModel.addressIndex.value ?: return@setOnClickListener
            val address = viewModel.addresses.value?.getOrNull(addressIndex) ?: return@setOnClickListener
            startActivity(
                Intent(this, ActivityPaymentRequest::class.java).apply {
                    putExtra(Constants.EXTRA_ADDRESS_VALUE, address.value)
                },
            )
        }
    }

    private fun bindObservers() {
        viewModel.multiAccountMode.observe(this) { multiAccountMode ->
            if (multiAccountMode) {
                goToAccountListImageView.visibility = View.VISIBLE
            } else {
                goToAccountListImageView.visibility = View.GONE
            }
        }

        val adapterAddressListener =
            object : AdapterAddressListener {
                override fun onAddressSelected(address: AddressViewEnriched) {
                    viewModel.selectAddress(address.addressIndex)
                }

                override fun onAddressEditLabel(address: AddressViewEnriched) {
                    editAddressLabel(address)
                }

                override fun onAddressCopy(address: AddressViewEnriched) {
                    clipBoardCopy(this@ActivityReceive, "monero address", address.value)
                }
            }

        val streetMode = PreferenceUtils.isStreetMode(this)
        val adapter = AdapterAddress(emptyList(), null, streetMode, adapterAddressListener)
        recyclerView.layoutManager = LinearLayoutManager(this)
        recyclerView.adapter = adapter
        viewModel.addressIndex.observe(this) { addressIndex ->
            adapter.submitSelectedAddressIndex(addressIndex)
        }
        viewModel.addresses.observe(this) { addresses: List<AddressViewEnriched>? ->
            adapter.submitAddresses((addresses ?: emptyList()).reversed())
        }
    }

    override fun onResume() {
        super.onResume()

        val isMultiAccountMode = PreferenceUtils.isMultiAccountMode(this)

        viewModel.multiAccountMode.postValue(isMultiAccountMode)
    }

    override fun onWalletServiceConnected(walletService: WalletService) {
        walletService.getWalletOrLog()?.let { walletWithData ->
            viewModel.refreshAddresses(walletWithData.walletView, walletWithData.wallet.currentAccountIndex)
        }
    }

    override fun onWalletUpdated(
        walletWithData: WalletWithData,
    ) {
        runOnUiThread {
            viewModel.refreshAddresses(walletWithData.walletView, walletWithData.wallet.currentAccountIndex)
        }
    }

    override fun onAddressGenerated(
        accountIndex: Int,
        addressIndex: Int,
    ) {
        runOnUiThread {
            if (walletService?.getWalletOrLog()?.wallet?.currentAccountIndex == accountIndex) {
                viewModel.selectAddress(addressIndex)
            }
        }
    }

    private fun editAddressLabel(address: AddressViewEnriched) {
        startActivity(
            Intent(this, ActivityAddressDetails::class.java).apply {
                putExtra(Constants.EXTRA_ACCOUNT_INDEX, address.accountIndex)
                putExtra(Constants.EXTRA_ADDRESS_INDEX, address.addressIndex)
            },
        )
    }
}

class ReceiveViewModel : ViewModel() {
    private var accountIndex: Int? = null

    val multiAccountMode: MutableLiveData<Boolean> = MutableLiveData(false)
    val addressIndex: MutableLiveData<Int?> = MutableLiveData(null)
    val addresses: MutableLiveData<List<AddressViewEnriched>> = MutableLiveData(null)

    fun refreshAddresses(
        walletView: WalletViewEnriched,
        accountIndex: Int,
    ) {
        val addresses = walletView.accounts.getOrNull(accountIndex)?.addresses ?: emptyList()
        this.addresses.value = addresses

        val accountChanged = this.accountIndex != accountIndex
        this.accountIndex = accountIndex
        val selectedAddress =
            if (accountChanged) {
                addresses.lastOrNull()
            } else {
                addressIndex.value?.let { addresses.getOrNull(it) } ?: addresses.lastOrNull()
            }
        selectAddress(selectedAddress?.addressIndex)
    }

    fun selectAddress(addressIndex: Int?) {
        this.addressIndex.value = addressIndex
    }
}
