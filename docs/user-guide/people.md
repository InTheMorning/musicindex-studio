# People

People keeps the persons that are in your feeds. A person can be an engineer, a singer or a writer.
Studio keeps a person in the data of your account. A person is not a feed.
Studio changes no feed when you make or change a person.

Select **People** at the bottom of the left panel to open the page.

## A value from People

Studio can propose the key or the website of a person when a credit has no value.
The proposal is not in the draft until you select **Use** or **Use All**.
Select **Use** for one field.
Select **Use All** in the panel **From People** to add all the values of one person.

The panel names the person and the number of proposals.
Select **Undo** to put back the earlier draft.
Examine the draft before you write it.

## What a person holds

- The name, the usual role, the picture address and the information address.
- The wallets. A wallet can have a node address or an LNURL address.
- The Nostr keys, the credit names and the support links.
- The artist or label that the person is in.

The usual role is the start value of a new credit. The payment pickers use the default payment address.

## A suggestion

Studio reads your feeds and finds names that can be one person. Each name shows as a suggestion on the page People.

1. Select a suggestion. The sheet **Check: {name}** opens.
2. Select the person in the menu **Person**. Select **A new person** to make a person.
3. Remove the mark from the check box of each item that is not this person.
4. The group **Websites** lists the websites of the selected credits. Each row gives the number of credits with that website.
5. Select **Make the Person**, or **Add 1 Item** or **Add N Items**.

If you have a person with the same name, the menu starts on that person.
Studio then adds the selected items to it.

Select **Hide This Suggestion** to hide a suggestion. Studio changes no person and no feed. The fold **Hidden suggestions** at the end of the People page lists each hidden suggestion. Select **Show Again** to put a suggestion back in the list.

## The page of a person

A person has **Profile**, **Credits**, **Payment** and **Settings** tabs. The **Profile** tab holds pictures, websites and Nostr keys.
A mark shows a field with a change. Select **Save** or **Discard** for these changes. The toolbar shows how many changes are not saved.
A control with a change has a mark at its start edge.

- Select **Save** to keep all the changes together. Save changes no feed.
- Select **Discard** to put back the saved values.
- Studio asks before you open a different page with a change that is not saved. Select **Keep Editing** to stay on the page. Select **Discard Changes** to open the other page.

### Profile

- The tab **Profile** has the groups **Pictures**, **Websites** and **Nostr keys**, in this sequence. Each value shows its source. Select **Edit** to change a picture or website.
- **Suggestions for the picture** and **Suggestions for the information address** show below their groups. Studio takes values from the person's Nostr profile, feed credits and artist or label feeds. Select **Add** to keep a suggested picture or website. Select **Make Default** to change the default, then select **Save**. Other values show in a closed list when a group has a value.
- **Add a Nostr Key** opens the sheet **Find a Nostr profile**. Type a name, an `npub` key or a NIP-05 address in the field. Then select **Search**, and select a result to add the key.
- **Linked artist and label pages** lists each artist or label page that this person links to. Each link stays in Studio. Select **Link to Their Artist or Label Page** to add a link. It opens "Link {name} to a page". Select **Find a Page for {name}** to open "Find a page for {name}". Its fold lists the artist and label pages of your feeds. A page that is not in your feeds is a read-only link, with the line "Read only". When you open the person, Studio reads each read-only page. A new picture, website, Nostr key or wallet of that page shows at its field with **Add**. Select **Remove** to remove a link. **Save** keeps the changes.
  - After **Save**, a sheet opens for each new link to a writable page that does not credit this person. It asks to add this person to the credits of that feed, with a role for that feed. Select **Review in 1 Feed** to make a change set. Studio writes the feed only after you review it.
  - Select **Not Now** to keep the link in Studio only. No feed changes.
  - When you remove a link to a page that credits this person, a sheet asks to remove the credit.
  - After the last sheet, one change set opens its review. Two or more show in **Changes to write** on the People page.

### Credits

- **Person feed** is the first section. A person feed is a feed for one person. It lists the releases that credit the person, so that apps can show these credits as confirmed.
  - Select **Make a Person Feed…**. Read the first line, and set its check box only if it is true. Each person keeps one person feed.
  - Examine the file host, the profile, the member pages, the credits and the payment address. Then select **Review in N Feeds**. Studio writes the person feed first, then each release.
  - The sheet can start with a warning that Music Index already has a person feed. Select **Link This Feed** if it is the feed of this person. Your credits then link to that feed, and Studio makes no new feed.
  - The splits of your releases do not change.
  - A person with an artist page needs no person feed. A credit can point to the artist page.
- **New credits to add** shows a release that credits the person and that the person feed does not list. Select **Add to the Person Feed**, or **Not This Person** to remove the row.
- **Credits** has the field **Name**, the usual role and the fold **Credited as**. Open the fold to see each credit name, its feeds and its roles. A credit with one of these names, or with a Nostr key of the tab **Profile**, counts as this person.
- In **Credited as**, brackets mark the usual role. **Remove** on a row removes only that name from the person. It changes no feed. The website of a person is in **Websites**, not on a credit name.
- **More from your feeds** lists items that can belong to this person. Select **Add to {name}** for an item. A row can tell you that the name of a Nostr profile is not the name of this person. Select **Correct the Feeds** to open **Check your feeds**. Examine the proposed corrections there. Select **Add Anyway** when the key is correct, for example for a band or a label.
- The row **Nostr key** of **Add a Credit Name** opens the sheet **Find a Nostr profile**.
- Select **Edit** on a credit name to change its saved values.

### Payment

- **Payment** shows the wallets. The default address is first, and has the tag **Default**. To change it, open **Actions** on a wallet address, then select **Make Default** or **Edit**. When you select **Edit**, the sheet names the other addresses that the edit removes. A change of a wallet changes no feed.
- Select **Add a Wallet** to add one. Select **Remove Wallet** below a wallet to remove it from the person.
- An LNURL address from the Nostr profile of a key of the person shows below the wallets. Select **Add to Wallet** to keep it, or **Dismiss** to hide it for this person. Open **Profile** to change the Nostr keys.
- Select **Edit** on a support link to change its values. Select **Save the Link** to keep them.

### Settings

- **Change your feeds** offers operations that affect feeds. See [Change your feeds](#change-your-feeds).
- **Merge with a Person** moves the items of a different person to this person. After a merge, select **Undo** in the notice to put both persons back.
- **Delete Person** deletes the person. No feed changes. Select **Undo** in the bar to put the person back when it is available.

### Fill a form and search Music Index

- **Add a Wallet**, **Add a Credit Name**, **Add a Support Link** and **Find a Nostr profile** each have **Fill From a Feed**. The sheet titles are "Fill this wallet from a feed", "Fill this credit name from a feed", "Fill this support link from a feed" and "Fill this Nostr key from a feed". Select a feed, and Studio fills the form with its values. You then add the values.
- Each search of Music Index reads fields, such as `artist:ann` or `kind:single`. A field that is not correct shows a message. A field that only HitIt can apply, such as `is:ready`, shows a note and no rows. A sheet that opens with a name searches that name as plain words until you edit the field. **Find a Page for {name}** on the page of a person searches only artist and label feeds, so a field such as `kind:` shows a note there.

## Find a page for a person

Select **Find a Page for {name}** on the page of a person. For a person with a linked page, select **Find Another Page** in the role line. The buttons open "Find a page for {name}". The search field stays at the top of the sheet. Studio searches the artist and label feeds on musicindex.org for the name that you type. The search changes no feed. It adds nothing to your collection.

The feeds are in three levels:

- **Confirmed**: the feed and its releases name each other and give the role.
- **Two-way links**: the feed and its releases name each other. The role comes from the release, or they give no role.
- **Claims**: no release names this feed back. Only the name matches.

Put the pointer on the type line of a row to see what its state means.

Select a feed to see its values. The sheet has two sections:

- **Link**: the check box **Link this page** starts selected. A page that is not in your feeds becomes a read-only link. A page that the person has shows "Already linked".
- **Fill**: select the check box of each value that you want.

The button shows **Link and Fill 2 Fields**, **Link** or **Fill 1 Field**, for example. Select it. Studio adds the values or the link that you select. The picture and website fields show the feed that gave their values. Select **Save** to keep the values. Select **Discard** to remove them.

- A picture and an information address start selected when the field is empty.
- A new wallet and a new Nostr key start clear. Make sure that the artist of a wallet is this person.
- The sheet has no check box for a value that the person has. It also omits the check box for a wallet or key of a different person.

## Check your feeds

Select **Check your feeds** to compare each feed with the person.
Studio uses the data that it has. It does not connect to a relay or to a wallet.

The page puts each feed in a group:

- **Needs a correction**. A credit can have no key, a different key, a different picture or no role.
- **Not your default address**. The feed pays the same wallet, but not with the default address. This is not an error.
- **Correct**. The feed agrees with the person.

Select a feed in **Needs a correction** or **Not your default address** to see its differences. The entry opens in the list.
Each difference shows the position, the type of value, the value of the feed and the value of the person. A missing value is **None**.

Select **Use {name}'s Values** to correct only that feed. The sheet "Correct the Feeds: {name}" opens with that feed.
Select **Open the Release** to open the feed in the editor. For another type of feed, the button is **Open the Playlist**, **Open the Artist Page** or **Open the Label Page**.

Select a feed in **Correct** to open it in the editor.

## Correct N Feeds

1. Select **Correct N Feeds**. The sheet "Correct the Feeds: {name}" opens.
2. Keep the check boxes that you want: **Nostr key**, **Payment address**, **Picture**, **Website** and **Role**.
3. Select **Replace other addresses named "{name}"** only when those addresses are yours too. Studio then pays your default address in their place. This box starts without a mark.
4. Remove the mark from the check box of each feed that you do not want to change.
5. Select **Review in N Feeds**. The page "Correct the Feeds" opens. Examine the changes, then write.

A credit that has a role keeps its role. A feed with no change is not in the list.
The sheet offers only changes that apply to the selected feeds.
If you clear each change, select a change to see its feeds again.
The page [Review and write your changes](review-and-write.md) explains the review.

## Change your feeds

The section **Change your feeds** has four operations. Each operation shows the feeds and a review before Studio writes.

- **Use This Address** changes the payment address of the person in the feeds that you select.
- **Rename** changes the name in the payments, in the credits, or in the two.
- **Add to All Releases** adds the person to each release of an artist or label.
- **Remove from Feeds** removes the person from the payments or the credits.

## A payee with no person

A payee that no person holds shows in the section **Payees with no person**. Select it to open its page.

On the People page, select the heading of a list to fold it. A long list starts closed, and a search opens the lists that it filters.

1. Select **Add to a Person**.
2. Select **A new person**, or select a person that you have. For a new person, check the name.
3. Select **Make the Person** or **Add the Wallet**.

You can also do this from the page of a person. Select **Add a Wallet**. The form is at the top of the sheet, and the payees with no person are below it. Select a payee to fill the form, then select **Add the Wallet**.
