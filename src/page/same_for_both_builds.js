((startOfTheRun) => {
  const loadedAt = performance.now();
  const now = () => Math.floor(startOfTheRun + performance.now() - loadedAt);

  const TrueDate = Date;
  const DateOfTheRun = new Proxy(TrueDate, {
    apply: () => new TrueDate(now()).toString(),
    construct: (target, given, made) =>
      Reflect.construct(
        target,
        given.length === 0 ? [now()] : given,
        made === DateOfTheRun ? target : made,
      ),
    get: (target, name) => (name === "now" ? now : Reflect.get(target, name)),
  });
  TrueDate.prototype.constructor = DateOfTheRun;
  globalThis.Date = DateOfTheRun;

  const format = Object.getOwnPropertyDescriptor(
    Intl.DateTimeFormat.prototype,
    "format",
  );
  Object.defineProperty(Intl.DateTimeFormat.prototype, "format", {
    ...format,
    get() {
      const formatted = format.get.call(this);
      return (date = now()) => formatted(date);
    },
  });
  const { formatToParts } = Intl.DateTimeFormat.prototype;
  Intl.DateTimeFormat.prototype.formatToParts = function (date = now()) {
    return formatToParts.call(this, date);
  };

  if (globalThis.Temporal !== undefined) {
    const { Now, Instant } = Temporal;
    const instant = () => Instant.fromEpochMilliseconds(now());
    const zoned = (zone = Now.timeZoneId()) =>
      instant().toZonedDateTimeISO(zone);
    Now.instant = instant;
    Now.zonedDateTimeISO = zoned;
    Now.plainDateTimeISO = (zone) => zoned(zone).toPlainDateTime();
    Now.plainDateISO = (zone) => zoned(zone).toPlainDate();
    Now.plainTimeISO = (zone) => zoned(zone).toPlainTime();
  }

  const numbersFrom = (seed) => {
    let state = seed;
    return () => {
      state = (state + 0x6d2b79f5) | 0;
      let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
      mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
      return (mixed ^ (mixed >>> 14)) >>> 0;
    };
  };
  const numberOfMath = numbersFrom(1);
  Math.random = () => numberOfMath() / 2 ** 32;

  const numberOfCrypto = numbersFrom(2);
  Crypto.prototype.getRandomValues = function (values) {
    const bytes = new Uint8Array(
      values.buffer,
      values.byteOffset,
      values.byteLength,
    );
    for (const place of bytes.keys()) bytes[place] = numberOfCrypto();
    return values;
  };
  if (Crypto.prototype.randomUUID !== undefined)
    Crypto.prototype.randomUUID = () => {
      const bytes = crypto.getRandomValues(new Uint8Array(16));
      bytes[6] = (bytes[6] & 15) | 64;
      bytes[8] = (bytes[8] & 63) | 128;
      const digits = [...bytes]
        .map((byte) => byte.toString(16).padStart(2, "0"))
        .join("");
      return [
        [0, 8],
        [8, 12],
        [12, 16],
        [16, 20],
        [20, 32],
      ]
        .map(([from, to]) => digits.slice(from, to))
        .join("-");
    };
})
