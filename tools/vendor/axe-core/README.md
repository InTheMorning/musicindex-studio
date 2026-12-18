# axe-core

This folder holds one vendored file of axe-core for the walks of the web apps (musicindex ADR 0148 R-UICHECK-3).

- Version: 4.14.1. The first line of `axe.min.js` gives the version.
- Source: `https://registry.npmjs.org/axe-core/-/axe-core-4.14.1.tgz`, the file `package/axe.min.js`.
- Integrity of the package file:
  `sha512-FHfa+lmNjQZfJz1q8wKqIDwC6DExcHt/pkjNQb09a3NPjCKg2rhu5qb2S4r76ASyFNNtuFooJpZe37OgudVGtQ==`.
- License: MPL-2.0, by Deque Systems, Inc. The text is in `LICENSE`. `LICENSE-3RD-PARTY.txt` gives the licenses
  of the parts that the file includes. The license of musicindex-lib does not apply to the files of this folder (musicindex ADR 0148
  R-UICHECK-3 item 5).

Only a walk script injects the file into a page. The UI of an app never loads it, and no app binary contains it.
`axeRun`, `axeFindings` and `contrastFindings` in `fit/web/fit-check.mjs` read its result.

To change the version, replace the three files from the package of the new version. Change the version and the
integrity in this file in the same commit, and run `node --test fit/tests/fit_check.test.mjs`.
