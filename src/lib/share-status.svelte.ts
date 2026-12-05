let message = $state<string | null>(null);

export function shareImportError(): string | null {
  return message;
}

export function setShareImportError(next: string | null) {
  message = next;
}
