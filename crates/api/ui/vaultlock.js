// The words of the time before the vault locks (ADR 0142). The core gives the
// times, so this module has no rule of its own.

import { t } from './text.js';

export const lockHint = () => t('vaultlock-studio-closes-the-vault');
// The hint of "At start" (ADR 0235 item 1).
export const startHint = () => t('vaultlock-the-keyring-keeps-a-key');

export function lockChoiceText(minutes) {
  if (minutes === 0) return t('vaultlock-never');
  if (minutes === 60) return t('vaultlock-1-hour');
  return t('vaultlock-minutes', { count: minutes });
}

export function unlockView(mode = 'passphrase', desktop = true) {
  const recovery = mode === 'recovery';
  return {
    label: recovery ? t('vaultlock-recovery-key') : t('vaultlock-passphrase'),
    button: recovery ? t('vaultlock-unlock-with-the-recovery-key') : t('vaultlock-unlock'),
    path: recovery ? '/vault/unlock-recovery' : '/vault/unlock',
    field: recovery ? 'recovery_key' : 'passphrase',
    links: desktop ? [
      { mode: recovery ? 'passphrase' : 'recovery', label: recovery ? t('vaultlock-use-the-passphrase') : t('vaultlock-lost-the-passphrase-use-the') },
      { mode: 'replace', label: t('vaultlock-lost-both-make-a-new') },
      { mode: 'collections', label: t('vaultlock-open-a-different-collection') },
    ] : [],
  };
}

export function vaultStepFor(error) {
  return error?.status === 404 && error.code === 'vault_required' ? 'create' : null;
}

export function lockCredentialRows(hasRecoveryKey, desktop = true) {
  return [
    ...(desktop ? [{ id: 'passphrase', label: t('vaultlock-passphrase'), button: t('vaultlock-change-the-passphrase') }] : []),
    { id: 'recovery', label: t('vaultlock-recovery-key'),
      text: hasRecoveryKey ? t('vaultlock-the-vault-has-a-recovery') : t('vaultlock-the-vault-has-no-recovery'),
      button: hasRecoveryKey ? t('vaultlock-make-a-new-recovery-key') : t('vaultlock-make-a-recovery-key'),
      hint: hasRecoveryKey ? t('vaultlock-the-old-key-stops-working') : '' },
  ];
}

export const keyringUnlockNotice = () => t('vaultlock-studio-could-not-open-the');

// Parallel requests share the keyring read and the unlock sheet.
export function lockedVaultUnlock({ desktop, unlockDevice, ask }) {
  let pending = null;
  return () => {
    if (!pending) pending = (async () => {
      if (desktop()) {
        try { await unlockDevice(); return true; }
        catch (error) { return ask(error?.code === 'device_unlock_off' ? undefined : keyringUnlockNotice()); }
      }
      return ask();
    })().finally(() => { pending = null; });
    return pending;
  };
}
