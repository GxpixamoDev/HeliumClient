const lifetime = 120_000;

export function readMarker(value) {
  if (typeof value?.scope !== "string" || !/^[a-f0-9]{16}$/.test(value.scope))
    throw Error("Invalid marker world.");
  if (value.clear === true) return { scope: value.scope, clear: true };
  if (
    !Array.isArray(value.position) ||
    value.position.length !== 3 ||
    !value.position.every(
      (n, i) =>
        Number.isSafeInteger(n) && Math.abs(n) <= (i === 1 ? 4096 : 30_000_000),
    )
  )
    throw Error("Invalid marker position.");
  if (
    typeof value.label !== "string" ||
    !value.label.trim() ||
    Array.from(value.label).length > 24 ||
    /[\p{Cc}\p{Cf}§]/u.test(value.label)
  )
    throw Error("Invalid marker name.");
  return {
    scope: value.scope,
    position: value.position,
    label: value.label.trim(),
  };
}

export class PartyMarkers {
  entries = new Map();

  set(id, author, value, now = Date.now()) {
    if (
      !Number.isSafeInteger(id) ||
      id < 0 ||
      typeof author !== "string" ||
      !author.trim() ||
      Array.from(author).length > 24 ||
      /[\p{Cc}\p{Cf}§]/u.test(author)
    )
      throw Error("Invalid marker author.");
    const marker = readMarker(value);
    if (marker.clear) return this.entries.delete(id);
    if (!this.entries.has(id) && this.entries.size >= 9) return false;
    this.entries.set(id, {
      marker: { ...marker, author },
      expires: now + lifetime,
    });
    return true;
  }

  prune(now = Date.now(), ids) {
    let changed = false;
    for (const [id, entry] of this.entries) {
      if (entry.expires <= now || (ids && !ids.has(id))) {
        this.entries.delete(id);
        changed = true;
      }
    }
    return changed;
  }

  snapshot() {
    return [...this.entries.values()].map((entry) => entry.marker);
  }
}
