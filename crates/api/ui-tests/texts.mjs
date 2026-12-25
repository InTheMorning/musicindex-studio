// Gives the English texts to the UI models before the Node tests start
// (musicindex ADR 0162). The test command loads it with `--import`. An error
// of a text fails the test that reads it.
import { readFileSync } from 'node:fs';
import { setTexts } from '../ui/text.js';

const source = readFileSync(new URL('../ui/texts/en.ftl', import.meta.url), 'utf8');
setTexts('en', [['en', source]], (error) => { throw error; });
