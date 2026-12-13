package org.monfluo.wallet.android.activity

import android.os.Bundle
import android.view.View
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
import org.monfluo.wallet.android.adapter.AdapterTransactionDetails
import org.monfluo.wallet.android.livedata.combineLiveDatas
import org.monfluo.wallet.android.model.TransactionViewEnriched
import org.monfluo.wallet.android.service.wallet.WalletService
import org.monfluo.wallet.android.service.wallet.WalletWithData
import org.monfluo.wallet.android.util.Constants
import org.monfluo.wallet.android.util.PreferenceUtils
import org.monfluo.wallet.android.util.component.ActivityMonero
import timber.log.Timber
import kotlin.math.max

class ActivityTransactionDetails : ActivityMonero() {
    private val viewModel: TransactionActivityViewModel by viewModels()

    private lateinit var transactionHash: String
    private lateinit var layoutView: View
    private lateinit var backImageView: ImageView

    private lateinit var transactionDetailsRecyclerView: RecyclerView

    private val adapterTransactionDetails: AdapterTransactionDetails =
        AdapterTransactionDetails(
            object : AdapterTransactionDetails.Listener {
                override fun onTransactionDescriptionUpdated(
                    transaction: TransactionViewEnriched,
                    description: String,
                ) {
                    Timber.w("Setting transaction notes is not implemented yet")
                }
            },
        )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        transactionHash = requireExtraOrFinish(Constants.EXTRA_TRANSACTION_ID) ?: return
        setContentView(R.layout.activity_transaction)

        layoutView = findViewById(R.id.transaction_activity_view)
        backImageView = findViewById(R.id.back_imageview)
        transactionDetailsRecyclerView = findViewById(R.id.transaction_details_recyclerview)

        transactionDetailsRecyclerView.layoutManager = LinearLayoutManager(this)
        transactionDetailsRecyclerView.adapter = adapterTransactionDetails

        bindWindowInsetsListener()
        bindObservers()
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
    }

    private fun bindObservers() {
        viewModel.streetModeAndTransaction.observe(this) { (streetMode, transaction) ->
            adapterTransactionDetails.submitTransaction(transaction)
            adapterTransactionDetails.submitStreetMode(streetMode)
        }
    }

    override fun onResume() {
        super.onResume()

        val isStreetModeMode = PreferenceUtils.isStreetMode(this)

        viewModel.streetMode.value = isStreetModeMode
    }

    override fun onWalletServiceConnected(walletService: WalletService) {
        walletService.getWalletOrLog()?.let { updateTransaction(it) }
    }

    override fun onWalletUpdated(walletWithData: WalletWithData) {
        runOnUiThread { updateTransaction(walletWithData) }
    }

    private fun updateTransaction(walletWithData: WalletWithData) {
        val transaction = walletWithData.walletView.transactions.find { it.transactionHash.toString() == transactionHash }
        if (transaction == null) {
            Timber.e("Transaction $transactionHash was not found in wallet view")
            finish()
            return
        }
        viewModel.transaction.value = transaction
    }
}

internal class TransactionActivityViewModel : ViewModel() {
    val streetMode: MutableLiveData<Boolean> = MutableLiveData(false)
    val transaction: MutableLiveData<TransactionViewEnriched?> = MutableLiveData()

    val streetModeAndTransaction =
        combineLiveDatas(
            streetMode,
            transaction,
        ) { streetMode, transaction ->
            return@combineLiveDatas Pair(streetMode!!, transaction)
        }
}
