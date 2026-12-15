import test from 'node:test';
import assert from 'node:assert/strict';
import { lockChoiceText, unlockView, vaultStepFor, lockCredentialRows } from '../ui/vaultlock.js';

test('each time of the lock has its words', () => {
  assert.equal(lockChoiceText(0), 'Never');
  assert.equal(lockChoiceText(1), '1 minute');
  assert.equal(lockChoiceText(10), '10 minutes');
  assert.equal(lockChoiceText(60), '1 hour');
});

test('desktop unlock gives recovery, passphrase and replacement controls', () => {
  const passphrase = unlockView();
  assert.deepEqual(passphrase.links.map((link) => link.label), [
    'Lost the passphrase? Use the Recovery Key', 'Lost both? Make a New Vault',
  ]);
  const recovery = unlockView(passphrase.links[0].mode);
  assert.equal(recovery.label, 'Recovery key');
  assert.equal(recovery.path, '/vault/unlock-recovery');
  assert.equal(recovery.field, 'recovery_key');
  assert.equal(recovery.button, 'Unlock with the Recovery Key');
  assert.equal(recovery.links[0].label, 'Use the Passphrase');
  assert.equal(unlockView(recovery.links[0].mode).field, 'passphrase');
  assert.deepEqual(unlockView('passphrase', false).links, []);
});

test('an absent vault selects the vault step', () => {
  assert.equal(vaultStepFor({ status: 404, code: 'vault_required' }), 'create');
  assert.equal(vaultStepFor({ status: 423, code: 'vault_locked' }), null);
  assert.equal(vaultStepFor({ status: 404, code: 'not_found' }), null);
});

test('Lock gives the credential rows for each shell and recovery state', () => {
  for (const hasKey of [false, true]) {
    const rows = lockCredentialRows(hasKey);
    assert.deepEqual(rows[0], { id: 'passphrase', label: 'Passphrase', button: 'Change the Passphrase' });
    assert.deepEqual(rows[1], {
      id: 'recovery', label: 'Recovery key',
      text: hasKey ? 'The vault has a recovery key.' : 'The vault has no recovery key.',
      button: hasKey ? 'Make a New Recovery Key' : 'Make a Recovery Key',
      hint: hasKey ? 'The old key stops working.' : '',
    });
    assert.deepEqual(lockCredentialRows(hasKey, false), [rows[1]]);
  }
});
