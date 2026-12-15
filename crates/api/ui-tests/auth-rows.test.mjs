import test from 'node:test';
import assert from 'node:assert/strict';
import { signInRows } from '../ui/account.js';

test('sign-in rows follow the chosen sequence', () => {
  assert.deepEqual(signInRows({ signer: true, remote: true, passkey: true }),
    ['email', 'or', 'signer', 'remote', 'passkey']);
});

test('unavailable methods have no row', () => {
  assert.deepEqual(signInRows({ remote: true }), ['email', 'or', 'remote']);
  assert.deepEqual(signInRows(), ['email']);
});
