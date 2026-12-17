/*
 * Copyright (c) 2017 m2049r
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 * http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
package org.monfluo.wallet.android.adapter

import android.view.LayoutInflater
import android.view.View
import android.view.View.OnLongClickListener
import android.view.ViewGroup
import android.widget.TextView
import androidx.core.content.ContextCompat
import androidx.recyclerview.widget.RecyclerView
import org.monfluo.wallet.android.R
import org.monfluo.wallet.android.model.EnoteViewEnriched
import org.monfluo.wallet.android.model.MoneroUnit
import org.monfluo.wallet.android.util.TextHelper
import org.monfluo.wallet.lib.data.EnoteId
import java.text.NumberFormat

class AdapterEnote(
    private var enotes: List<EnoteViewEnriched>,
    private val streetMode: Boolean,
    private val listener: AdapterEnoteListener,
) : RecyclerView.Adapter<AdapterEnote.ViewHolder>() {
    private val selectedEnotes: MutableMap<EnoteId, EnoteViewEnriched> = HashMap()
    private var editing = false

    fun submitList(enotes: List<EnoteViewEnriched>) {
        if (this.enotes != enotes) {
            this.enotes = enotes
            notifyDataSetChanged()
        }
    }

    fun getSelectedEnotes(): Map<EnoteId, EnoteViewEnriched> = selectedEnotes

    fun deselectEnote(enote: EnoteViewEnriched) {
        selectedEnotes.remove(enote.id)
        if (selectedEnotes.isEmpty()) {
            editing = false
        }
        notifyDataSetChanged()
    }

    fun selectEnote(enote: EnoteViewEnriched) {
        editing = true
        selectedEnotes[enote.id] = enote
        notifyDataSetChanged()
    }

    operator fun contains(enote: EnoteViewEnriched): Boolean = selectedEnotes.containsKey(enote.id)

    override fun onCreateViewHolder(
        viewGroup: ViewGroup,
        viewType: Int,
    ): ViewHolder {
        val view =
            LayoutInflater
                .from(viewGroup.context)
                .inflate(R.layout.recycler_view_item_enote, viewGroup, false)
        return ViewHolder(listener, view, streetMode)
    }

    override fun onBindViewHolder(
        viewHolder: ViewHolder,
        position: Int,
    ) {
        val enote = enotes[position]
        viewHolder.bind(editing, enote, selectedEnotes)
    }

    override fun getItemCount(): Int = enotes.size

    interface AdapterEnoteListener {
        fun onEnoteSelected(enote: EnoteViewEnriched)
    }

    class ViewHolder(
        private val listener: AdapterEnoteListener,
        view: View,
        private val streetMode: Boolean,
    ) : RecyclerView.ViewHolder(view),
        View.OnClickListener,
        OnLongClickListener {
        private var enote: EnoteViewEnriched? = null
        private var editing = false

        init {
            view.setOnClickListener(this)
            view.setOnLongClickListener(this)
        }

        fun bind(
            editing: Boolean,
            enote: EnoteViewEnriched,
            selectedEnotes: Map<EnoteId, EnoteViewEnriched>,
        ) {
            this.editing = editing
            this.enote = enote
            val selected = selectedEnotes.containsKey(enote.id)
            val pubKeyTextView = itemView.findViewById<TextView>(R.id.enote_public_key_textview)
            val amountTextView = itemView.findViewById<TextView>(R.id.enote_amount_textview)
            val addressTextView = itemView.findViewById<TextView>(R.id.enote_address_textview)
            val globalIdxTextView = itemView.findViewById<TextView>(R.id.enote_global_index_textview)
            val outpointTextView = itemView.findViewById<TextView>(R.id.enote_coin_textview)
            val balanceString = TextHelper.getDisplayAmount(enote.amount, MoneroUnit.MONERO, streetMode)
            amountTextView.text = itemView.resources.getString(R.string.tx_amount_no_prefix, balanceString)
            pubKeyTextView.text = enote.publicKey.toString()
            addressTextView.text = TextHelper.formatAddress(enote.address)
            globalIdxTextView.text =
                itemView.resources.getString(
                    R.string.global_index_text,
                    NumberFormat.getInstance().format(enote.globalOutputIndex),
                )
            outpointTextView.text =
                itemView.resources.getString(
                    R.string.outpoint_text,
                    "${enote.id.transactionHash}:${enote.id.outputIndex}",
                )
            if (selected) {
                itemView.backgroundTintList =
                    ContextCompat.getColorStateList(itemView.context, R.color.oled_colorSecondary)
            } else if (enote.isFrozen) {
                itemView.backgroundTintList =
                    ContextCompat.getColorStateList(itemView.context, R.color.oled_frozen_utxo)
            } else if (!enote.isUnlocked) {
                itemView.backgroundTintList =
                    ContextCompat.getColorStateList(itemView.context, R.color.oled_locked_utxo)
            } else {
                itemView.backgroundTintList =
                    ContextCompat.getColorStateList(
                        itemView.context,
                        R.color.oled_dialogBackgroundColor,
                    )
            }
        }

        override fun onClick(view: View) {
            if (!editing) return
            val unlocked = enote?.isUnlocked == true
            if (unlocked) {
                enote?.let { listener.onEnoteSelected(it) }
            }
        }

        override fun onLongClick(view: View): Boolean {
            if (editing) return false
            val unlocked = enote?.isUnlocked == true
            if (unlocked) {
                enote?.let { listener.onEnoteSelected(it) }
            }
            return unlocked
        }
    }
}
