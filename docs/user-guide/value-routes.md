# Value routes

A value route tells apps who gets the payments for your music.
Each recipient has a share or percent of the payment.

Studio shows the recipients of one payment block for the release and for each track.
Studio keeps the payment values that the editor does not show.
For example, it keeps value time splits and extra payment blocks the same.

## Release recipients

1. Open the release.
2. Select the tab **Payments**.

The release recipients get the payments for each track that has no recipients of its own.
If the release has no recipients, select **Add a recipient**.

When the release has a payment block, Studio shows two groups, **Recipients** and **Fees**.

## Add a recipient

1. Select **Add a recipient**. The sheet "Add a Recipient" opens.
2. Fill in the form. You can also select a row from **Your people** or **Payees with no person**, and the form gets its values. A long list starts closed: select its heading to open it.
3. Select **Add the Recipient**. The first recipient of an empty list starts with the split 100. For each other recipient, type the split in its row.

The form has these fields:

| Field | What to enter |
| --- | --- |
| Type | **Node Address** or **LNURL Address**. |
| Address | The public key of the Node address (66 hexadecimal characters), or an LNURL address such as `name@example.com`. |
| Name | The name of the recipient. |
| Custom key (optional) | Some nodes need this key to find the wallet. This field shows only for **Node Address**. |
| Account (optional) | The account on that node. This field shows only for **Node Address**. |

To copy recipients, select **Copy from a Feed** below the form. Type the name of the feed. Open the feed or one of its tracks. Select the recipients. Each row shows the percent in the source.

Select **Add 1 Recipient** or the button that shows the number of selected recipients. Studio gives the new recipients no split unless you add one recipient to an empty list.

A warning identifies a recipient on a node that is no longer available. The node cannot receive payments.
The artist needs a new wallet for payments. On the wallet page, select **Change Address** and type the new address.

## An open recipient

Each line shows the name, a bar, the percent and the address.
Select **Shares** or **Percent** adjacent to **Split**. If the block has more than one recipient and the split is correct, the line below shows the other value.

The percent of a fee also comes from the shares of all recipients.
To make a recipient a fee, select the check box "Fee".
The recipient then moves to the group **Fees**. Its split is a number of shares, as for each other recipient.
A line below the fees names each fee. The fee comes out of the payment, not on top of it.

In each group, the rows sort by split, the biggest first. They sort when you leave the row. When you change a list of recipients, the feed gets the same sequence. A list that you do not change stays as it is in the feed.

An open recipient also has:

- Open **Actions** on the recipient address to select **Change…** or **Add to People**. Select **Fill From a Feed** in the change sheet. The sheet "Fill this recipient from a feed" opens and fills the form from your selection.
- **Remove**.

## Recipients for one track

A track uses the release recipients by default.
To give a track its own recipients:

1. Open the track page.
2. In **Payments**, select **Give This Track Its Own Recipients**.
3. Edit the recipients as for the release.

If the release has a payment block, Studio copies the first block without its value time splits. Otherwise Studio opens "Add a Recipient".

The recipients of the track replace the release recipients for that track only.
To go back, select **Use the Release Recipients**. Studio asks you to confirm.
