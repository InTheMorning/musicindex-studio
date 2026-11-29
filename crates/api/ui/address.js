// Address field models (ADR 0279 items 13 and 14).

// Use the repair only while the field still holds the text sent to the core.
export function addressAfterBlur(current, sent, answer) {
  return answer && answer.repair && current === sent ? answer.repair : null;
}
