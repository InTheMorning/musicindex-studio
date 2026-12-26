// The undo step of a delete (ADR 0320 items 1 to 9). Delete Person and
// Remove from Collection add one step to a history of the app. The page that
// opens after the delete shows **Undo**. **Redo** shows after an undo.
import { html, useContext, useRef, useState, createContext } from './vendor/htm-preact-standalone.module.js';
import { makeHistory } from './undohistory.js';
import { t } from './text.js';
import { errorLine } from './errors.js';

const DeleteUndoContext = createContext(null);

// The status texts of the bar (ADR 0320 items 6 and 11).
export const undoNoticeText = Object.freeze({
  personDeleted: (name) => t('undonotice-is-deleted', { name: String(name) }),
  feedRemoved: (title) => t('undonotice-is-removed', { title: String(title) }),
});

// The model of the bar: the status text, and if **Undo** and **Redo** work.
// `changed` gets no argument and runs after each change of the model. `done`
// runs after a successful undo or redo, so that the pages read their data
// again. The step stays while the app is open. A new delete replaces it
// (ADR 0320 item 3). After a failed undo or redo, the model gives the core error.
// The step goes (ADR 0320 item 9).
export function makeDeleteUndo(api, { changed = () => {}, done = () => {} } = {}) {
  const history = makeHistory({ limit: 1 });
  let text = '';
  let destination = null;
  let failure = null;
  let lineSeen = false;
  let running = false;
  const model = (page = destination) => {
    if (page !== destination) return { text: '', line: '', error: false, canUndo: false, canRedo: false };
    return {
      text: failure !== null ? failure : (history.canUndo ? text : ''),
      line: failure !== null ? failure : (lineSeen || !history.canUndo ? '' : text),
      error: failure !== null,
      canUndo: !running && history.canUndo,
      canRedo: !running && history.canRedo,
    };
  };
  const run = async (direction) => {
    if (running) return;
    const step = direction === 'undo' ? history.undo(null) : history.redo(null);
    if (step === null) return;
    failure = null;
    running = true;
    changed();
    try {
      await history.perform(step, direction);
      done();
    } catch (error) {
      failure = errorLine(error, t('undonotice-studio-could-not-undo-this'));
    } finally {
      running = false;
      changed();
    }
  };
  return {
    model,
    // `redo` sends the same delete again. It asks for no confirmation.
    record(statusText, redo, page = null, reload) {
      destination = page;
      history.clear();
      failure = null;
      text = statusText;
      lineSeen = false;
      history.recordOperation({
        undo: async () => {
          await api('/undo', { method: 'POST' });
          await reload?.();
        },
        redo,
      });
      changed();
    },
    // A delete with no core record removes the step.
    clear() {
      history.clear();
      failure = null;
      changed();
    },
    leaveLine() {
      lineSeen = true;
      changed();
    },
    undo: () => run('undo'),
    redo: () => run('redo'),
  };
}

// The `model`, `record`, `undo` and `redo` of the delete step.
export function useDeleteUndo() {
  return useContext(DeleteUndoContext);
}

// The actions that `useDeleteUndo()` gives with `model`. A page calls only
// these. `clear` was missing once, and **Remove from Collection** then failed
// after the remove.
export const DELETE_UNDO_ACTIONS = Object.freeze(['record', 'undo', 'redo', 'clear', 'leaveLine']);

// Holds the one delete step of the app.
// The window event after a successful undo or redo of a delete step. The
// shell and the pages that show data from the core load it again (ADR 0228
// item 4).
export const UNDO_COMPLETE = 'studio-undo-complete';

export function DeleteUndoProvider({ api, children }) {
  const [model, setModel] = useState({ text: '', line: '', error: false, canUndo: false, canRedo: false });
  const control = useRef(null);
  if (control.current === null) {
    control.current = makeDeleteUndo(api, {
      changed: () => setModel(control.current.model()),
      done: () => window.dispatchEvent(new Event(UNDO_COMPLETE)),
    });
  }
  // Each action of the control, made one time, so that a page that calls
  // it gets the same function at each render.
  const actions = useRef(null);
  if (actions.current === null) {
    actions.current = Object.fromEntries(DELETE_UNDO_ACTIONS.map((name) => [name, (...args) => control.current[name](...args)]));
  }
  const value = { model, forPage: (page) => control.current.model(page), ...actions.current };
  return html`<${DeleteUndoContext.Provider} value=${value}>${children}<//>`;
}
