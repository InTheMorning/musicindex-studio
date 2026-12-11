# Agent Checks Of The Older Steps On 2026-12-11

This review records the agent checks of eight older steps. They come from [the open older human tests](2026-11-14-open-older-human-tests.md). It makes no rule.

## Method

- The agent used builds of `57a64e9`, with the version 0.1.0-rc.39. Steps B2, B5 to B8 and B10 used the local API with the UI in headless Chromium. Step B9 used `studio-server`. Step D2 used the release binary of the desktop app on Xvfb.
- The file host was a test host on the computer. The data was test data. No step used a real file host, a real account or a device.
- The agent compared each written feed with its previous file, and it examined the screenshots.
- The fit check ran at 390 px and at 761 px. It gave only finding 150.

## Results

| Step | Result | Evidence |
| --- | --- | --- |
| B2 | Passed | Review showed the new recipient and the new support link. The write put the two values into the feed. |
| B5 | Passed, with findings 149, 152 and 153 | **Correct 2 Feeds**, **Detailed**, **Show the Whole File** and **Show Only the Changes** operated. After the write, each feed had the correct Nostr key. |
| B6 | Passed, with findings 150 and 151 | The suggestion made a person. **Use This Address**, **Rename**, **Add to All Releases** and **Remove from Feeds** each wrote the correct change. The splits 60 and 40 became 54, 36 and 10 after the add. They were 60 and 40 again after the remove. |
| B7 | Passed | **Discard** gave back the role and the website. **Save** kept them after the page opened again. The copy gave the full `npub`. |
| B8 | Passed | The merge and the delete made no draft. The two links put the credit into the artist page and the label page. After the remove of one link, the next write removed only the credit of the label page. |
| B9 | Passed | After a passphrase change in one session, the other session went to the sign-in page at its next action. The session that made the change stayed signed in. The old passphrase no longer gave a sign-in. |
| B10 | Passed | The audio played. The browser sent the request for the audio file to the file host, not to Studio. |
| D2 | Passed | The agent dragged each file from a file manager. The sheet for MSP 2.0 backups showed the file and **Import 1 Backup**. The account import refused a JSON file with "Select a .tar account file". It took an account archive and asked for the passphrase of that archive. |

## Limits

- In step B9, the UI has the passphrase change only on the page "Add a sign-in method", after a sign-in with the recovery key. Thus the agent made one change through the API and one change in the UI.
- Step D2 did not complete the two imports. It proves only that each target takes the file.

## Findings

The checks found six defects. [The UI findings](2026-11-23-ui-findings.md) record them as findings 149 to 154. The agent corrected them on the same day. The walk of the corrections found finding 155, which is also corrected.
