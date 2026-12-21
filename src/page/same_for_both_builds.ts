declare const startOfTheRun: number;

(() => {
  const loadedAt = performance.now();
  const now = () => startOfTheRun + Math.round(performance.now() - loadedAt);

  function memberOf<Holder, Name extends keyof Holder>(
    holder: Holder,
    name: Name,
  ) {
    return holder[name];
  }

  function ofAnyType(value: unknown) {
    return value;
  }

  function isConstructor(
    made: unknown,
  ): made is new (...given: unknown[]) => unknown {
    return typeof made === "function" && "prototype" in made;
  }

  const TrueDate = Date;
  const DateOfTheRun = new Proxy(TrueDate, {
    apply: () => new TrueDate(now()).toString(),
    construct: (target, given: readonly unknown[], made) =>
      Reflect.construct<readonly unknown[], Date>(
        target,
        given.length === 0 ? [now()] : given,
        isConstructor(made) ? made : target,
      ),
    get: (target, name) =>
      name === "now" ? now : ofAnyType(Reflect.get(target, name)),
  });
  TrueDate.prototype.constructor = DateOfTheRun;
  globalThis.Date = DateOfTheRun;

  const startingNow = (
    formatOf: (this: Intl.DateTimeFormat) => Intl.DateTimeFormat["format"],
  ) => ({
    get(this: Intl.DateTimeFormat) {
      const formatted = formatOf.call(this);
      return (date: Parameters<typeof formatted>[0] = now()) => formatted(date);
    },
  });
  const format = Object.getOwnPropertyDescriptor(
    Intl.DateTimeFormat.prototype,
    "format",
  );
  const formatOf = format && memberOf(format, "get");
  if (formatOf !== undefined)
    Object.defineProperty(Intl.DateTimeFormat.prototype, "format", {
      ...format,
      ...startingNow(formatOf),
    });
  const formatToParts = memberOf(
    Intl.DateTimeFormat.prototype,
    "formatToParts",
  );
  Intl.DateTimeFormat.prototype.formatToParts = function (date = now()) {
    return formatToParts.call(this, date);
  };

  if ("Temporal" in globalThis) {
    const { Now, Instant } = Temporal;
    const instant = () => Instant.fromEpochMilliseconds(now());
    const zoned = (zone: Temporal.TimeZoneLike = Now.timeZoneId()) =>
      instant().toZonedDateTimeISO(zone);
    Object.assign(Now, {
      instant,
      zonedDateTimeISO: zoned,
      plainDateTimeISO: (zone?: Temporal.TimeZoneLike) =>
        zoned(zone).toPlainDateTime(),
      plainDateISO: (zone?: Temporal.TimeZoneLike) => zoned(zone).toPlainDate(),
      plainTimeISO: (zone?: Temporal.TimeZoneLike) => zoned(zone).toPlainTime(),
    });
  }

  function numbersFrom(seed: number) {
    let state = seed;
    return () => {
      state = (state + 0x6d2b79f5) | 0;
      let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
      mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
      return (mixed ^ (mixed >>> 14)) >>> 0;
    };
  }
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
  if ("randomUUID" in Crypto.prototype)
    Crypto.prototype.randomUUID = () => {
      const digits = [...crypto.getRandomValues(new Uint8Array(16))]
        .map((byte, place) => {
          if (place === 6) return (byte & 15) | 64;
          return place === 8 ? (byte & 63) | 128 : byte;
        })
        .map((byte) => byte.toString(16).padStart(2, "0"))
        .join("");
      return `${digits.slice(0, 8)}-${digits.slice(8, 12)}-${digits.slice(12, 16)}-${digits.slice(16, 20)}-${digits.slice(20, 32)}` as const;
    };
})();
