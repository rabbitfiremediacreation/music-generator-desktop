type Provider = { readonly id: string; readonly name: string };

// Some catalog provider names describe a single checkpoint instead of the whole family.
const familyOverrides: Readonly<Record<string, string>> = { heartmula: "HeartMuLa" };

/** Return the short, user-facing family name of a model provider, if it is known. */
export function modelFamilyName(providers: readonly Provider[], provider: string): string | undefined {
  return familyOverrides[provider] ?? providers.find(({ id }) => id === provider)?.name;
}

/** Prefix a model label with its family unless the label already starts with that family. */
export function withModelFamily(family: string | undefined, label: string): string {
  return !family || label.startsWith(family) ? label : `${family} · ${label}`;
}
