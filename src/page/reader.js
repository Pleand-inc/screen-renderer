(globalThis.reader ??= (() => {
  const fieldsWithAText =
    "textarea, input:not([type=checkbox], [type=radio], [type=hidden], [type=range], [type=color], [type=file], [type=image])";
  const canBePressed = [
    "a[href]",
    "button",
    "input",
    "select",
    "textarea",
    "summary",
    "label",
    ...[
      "button",
      "link",
      "tab",
      "menuitem",
      "option",
      "checkbox",
      "radio",
      "switch",
    ].map((role) => `[role=${role}]`),
  ].join(", ");
  const read = [];
  const pressed = [];
  let hovered;
  let held;

  const inOneLine = (text) => (text ?? "").replaceAll(/\s+/g, " ").trim();

  const nameOf = (element) => inOneLine(element.textContent).slice(0, 40);

  const rounded = ({ top, left, width, height }) => ({
    top: Math.round(top),
    left: Math.round(left),
    width: Math.round(width),
    height: Math.round(height),
  });

  let round;
  let watching;

  function noteTheRound(records) {
    for (const record of records) {
      if (record.type === "childList") {
        round.added += 1;
        continue;
      }
      const { target, attributeNamespace, attributeName, oldValue } = record;
      const values = round.firsts.get(target) ?? new Map();
      const key = `${attributeNamespace} ${attributeName}`;
      if (!values.has(key))
        values.set(key, { namespace: attributeNamespace, name: attributeName, oldValue });
      round.firsts.set(target, values);
    }
  }

  function valueNow(target, { namespace, name }) {
    return name === null ? target.data : target.getAttributeNS(namespace, name);
  }

  function beginARound() {
    endTheAnimations();
    watching?.disconnect();
    round = { added: 0, firsts: new Map() };
    watching = new MutationObserver(noteTheRound);
    watching.observe(document, {
      attributes: true,
      attributeOldValue: true,
      characterData: true,
      characterDataOldValue: true,
      childList: true,
      subtree: true,
    });
    return new Promise((resolve) => requestAnimationFrame(() => resolve(true)));
  }

  function changesOfTheRound() {
    if (round === undefined) return 1;
    noteTheRound(watching.takeRecords());
    watching.disconnect();
    let changes = round.added;
    for (const [target, values] of round.firsts)
      for (const value of values.values())
        if (valueNow(target, value) !== value.oldValue) changes += 1;
    return changes;
  }

  function endTheAnimations() {
    for (const animation of document.getAnimations())
      if (
        animation.playbackRate === 0 ||
        animation.effect?.getComputedTiming().endTime === Infinity
      )
        animation.cancel();
      else animation.finish();
  }

  function hideTheCaret() {
    if (globalThis.hidingTheCaret !== undefined) return;
    globalThis.hidingTheCaret = new CSSStyleSheet();
    hidingTheCaret.replaceSync("* { caret-color: transparent !important }");
    document.adoptedStyleSheets.push(hidingTheCaret);
  }

  function scrollsInTheWindow(element) {
    return (
      element.clientHeight > innerHeight / 2 &&
      element.scrollHeight > element.clientHeight + 1 &&
      (element === document.documentElement ||
        ["auto", "scroll"].includes(getComputedStyle(element).overflowY))
    );
  }

  function still() {
    hideTheCaret();
    endTheAnimations();
    const elements = [...document.querySelectorAll("*")];
    const feet = elements
      .filter((element) => element.checkVisibility())
      .map((element) => element.getBoundingClientRect())
      .filter(({ width, height }) => width > 0 && height > 0)
      .map(({ bottom }) => bottom);
    const foot = feet.reduce((most, one) => Math.max(most, one), 1);
    return {
      height: Math.min(innerHeight, Math.ceil(foot)),
      window: innerHeight,
      is_too_high: elements.some(scrollsInTheWindow),
    };
  }

  let below = new Map();
  let withTheWindow = new WeakSet();

  const isShown = (element) => element.checkVisibility({ visibilityProperty: true });

  function* drawnFeet() {
    for (const element of document.querySelectorAll("*"))
      if (element.childElementCount === 0 && isShown(element)) {
        const { width, height, bottom } = element.getBoundingClientRect();
        if (width > 0 && height > 0) yield [element, bottom];
      }
    const texts = document.createTreeWalker(document.documentElement, NodeFilter.SHOW_TEXT);
    const range = document.createRange();
    for (let text = texts.nextNode(); text !== null; text = texts.nextNode())
      if (text.data.trim() !== "" && text.parentElement !== null && isShown(text.parentElement)) {
        range.selectNodeContents(text);
        const { width, height, bottom } = range.getBoundingClientRect();
        if (width > 0 && height > 0) yield [text, bottom];
      }
  }

  function measure(first) {
    if (first) {
      below = new Map();
      withTheWindow = new WeakSet();
    }
    const now = new Map();
    for (const [drawn, bottom] of drawnFeet()) {
      const past = Math.round(bottom) - innerHeight;
      if (past > 0) now.set(drawn, past);
    }
    let earlierFits = below.size > 0;
    for (const [drawn, past] of below)
      if (now.get(drawn) === past) withTheWindow.add(drawn);
      else earlierFits = false;
    for (const drawn of [...now.keys()]) if (withTheWindow.has(drawn)) now.delete(drawn);
    below = now;
    const lowest = [...now.values()].reduce((most, one) => Math.max(most, one), 0);
    return {
      foot: now.size === 0 ? 0 : innerHeight + lowest,
      below: now.size > 0,
      scrolls: [...document.querySelectorAll("*")].some(scrollsInTheWindow),
      earlier_fits: earlierFits,
    };
  }

  function facts(requested) {
    const { href, origin, pathname, search } = location;
    const asked = new URL(requested, origin);
    const isTheSame =
      origin === asked.origin &&
      pathname === asked.pathname &&
      search === asked.search;
    return {
      title: document.title,
      ended_at: isTheSame
        ? null
        : href.startsWith(`${asked.origin}/`)
          ? pathname + search
          : href,
    };
  }

  function ownLettersOf(element) {
    const letters = [];
    for (const node of element.childNodes)
      if (node.nodeType === Node.TEXT_NODE)
        for (const { 0: letter, index } of node.data.matchAll(/[^]/gu))
          letters.push({ letter, node, start: index, end: index + letter.length });
      else if (node.nodeType === Node.ELEMENT_NODE)
        letters.push({ letter: " " });
    return letters;
  }

  function wordsOf(element) {
    const words = [];
    let word;
    for (const { letter, node, start, end } of ownLettersOf(element))
      if (/\s/.test(letter)) word = undefined;
      else {
        if (word === undefined) {
          word = { text: "", first: { node, start } };
          words.push(word);
        }
        word.text += letter;
        word.last = { node, end };
      }
    return words;
  }

  function ownTextOf(element) {
    if (element.matches(fieldsWithAText))
      return inOneLine(element.value || element.placeholder);
    if (element.localName === "select")
      return inOneLine(element.selectedOptions[0]?.textContent);
    return wordsOf(element)
      .map(({ text }) => text)
      .join(" ");
  }

  function standsInALine(node) {
    return (
      node.nodeType === Node.TEXT_NODE ||
      (node.nodeType === Node.ELEMENT_NODE &&
        node.localName !== "svg" &&
        getComputedStyle(node).display.startsWith("inline"))
    );
  }

  function linesOf(rects) {
    const lines = [];
    const sorted = rects
      .filter(({ width }) => width > 0)
      .toSorted((one, other) => one.top - other.top);
    for (const rect of sorted) {
      const last = lines.at(-1);
      if (last === undefined || (rect.top + rect.bottom) / 2 > last[0].bottom)
        lines.push([rect]);
      else last.push(rect);
    }
    return lines;
  }

  function linesOfTheTextIn(element, own) {
    if (own === "" || element.matches(`select, ${fieldsWithAText}`))
      return { characters: 0, lines: 0 };
    const nodes = [...element.childNodes].filter(standsInALine);
    const rects = nodes.flatMap((node) => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return [...range.getClientRects()];
    });
    const text = nodes.map(({ textContent }) => textContent).join("");
    return { characters: inOneLine(text).length, lines: linesOf(rects).length };
  }

  function borderOf(styles) {
    const sides = ["top", "right", "bottom", "left"].map((side) =>
      styles.getPropertyValue(`border-${side}-width`) === "0px"
        ? "none"
        : styles.getPropertyValue(`border-${side}`),
    );
    return (new Set(sides).size === 1 ? sides.slice(0, 1) : sides).join(" / ");
  }

  function valueOf(styles, name) {
    if (name === "border") return borderOf(styles);
    const value = styles.getPropertyValue(name);
    return ["margin", "grid-template-columns"].includes(name)
      ? value.replaceAll(
          /[\d.]+px/g,
          (pixels) => `${Math.round(parseFloat(pixels))}px`,
        )
      : value;
  }

  function pixelsOutOfTheElementAround(element, { position, display }) {
    let around = element.parentElement;
    while (around !== null && getComputedStyle(around).display === "contents")
      around = around.parentElement;
    if (
      around === null ||
      display === "contents" ||
      ["absolute", "fixed"].includes(position)
    )
      return 0;
    const inner = element.getBoundingClientRect();
    const outer = around.getBoundingClientRect();
    return Math.max(inner.right - outer.right, outer.left - inner.left);
  }

  function overflowOf(element, { styles, holdsOneThatOverflows }) {
    const wider =
      styles.display === "inline" || holdsOneThatOverflows
        ? 0
        : element.scrollWidth - element.clientWidth;
    const most = Math.round(
      Math.max(wider, pixelsOutOfTheElementAround(element, styles)),
    );
    return most > 1 ? most : 0;
  }

  function headingIn(element) {
    const headings = ":is(h1, h2, h3, h4, h5, h6)";
    return element.querySelector(
      `:scope > ${headings}, :scope > :is(div, header):first-child > ${headings}`,
    );
  }

  function elementsLaidOutIn(element) {
    return ["svg", "select"].includes(element.localName)
      ? []
      : [...element.children].filter(
          (child) =>
            child.checkVisibility() ||
            getComputedStyle(child).display === "contents",
        );
  }

  function elements(names) {
    const found = [];
    read.length = 0;
    const add = (element, parent, above) => {
      const styles = getComputedStyle(element);
      const title = headingIn(element);
      const heading = title === null ? above : nameOf(title);
      const own = ownTextOf(element);
      const place = read.push(element) - 1;
      const told = {
        parent,
        tag: element.localName,
        heading,
        text: nameOf(element) || own.slice(0, 40),
        own,
        place: rounded(element.getBoundingClientRect()),
        ...linesOfTheTextIn(element, own),
        styles: names.map((name) => valueOf(styles, name)),
      };
      found.push(told);
      const holdsOneThatOverflows = elementsLaidOutIn(element)
        .map((child) => add(child, place, heading))
        .includes(true);
      told.overflow = overflowOf(element, { styles, holdsOneThatOverflows });
      return holdsOneThatOverflows || told.overflow > 0;
    };
    add(document.body, null, "");
    return found;
  }

  function placeOfTheLine(rects) {
    const left = Math.min(...rects.map((rect) => rect.left));
    const top = Math.min(...rects.map((rect) => rect.top));
    const right = Math.max(...rects.map((rect) => rect.right));
    const bottom = Math.max(...rects.map((rect) => rect.bottom));
    return rounded({ left, top, width: right - left, height: bottom - top });
  }

  function placesOfWords({ element: place, from, to }) {
    const element = read[place];
    if (element.matches(`select, ${fieldsWithAText}`))
      return [rounded(element.getBoundingClientRect())];
    const words = wordsOf(element);
    const [first, last] = [words[from]?.first, words[to - 1]?.last];
    if (first === undefined || last === undefined) return [];
    const range = document.createRange();
    range.setStart(first.node, first.start);
    range.setEnd(last.node, last.end);
    return linesOf([...range.getClientRects()]).map(placeOfTheLine);
  }

  function isOneThatCanBePressed(element) {
    const { width, height } = element.getBoundingClientRect();
    if (width === 0 || height === 0 || element.matches(":disabled"))
      return false;
    const above = element.parentElement;
    const hasTheHand = (one) => getComputedStyle(one).cursor === "pointer";
    return (
      element.matches(canBePressed) ||
      (element.hasAttribute("tabindex") && element.tabIndex >= 0) ||
      (hasTheHand(element) && (above === null || !hasTheHand(above)))
    );
  }

  function pressable(names) {
    pressed.length = 0;
    pressed.push(
      ...[...document.body.querySelectorAll("*")].filter(isOneThatCanBePressed),
    );
    return pressed.map((element, index) => ({
      tag: element.localName,
      text: nameOf(element) || ownTextOf(element).slice(0, 40),
      place: rounded(element.getBoundingClientRect()),
      styles: stylesOf(index, names),
    }));
  }

  function stylesOf(index, names) {
    const styles = getComputedStyle(pressed[index]);
    return names.map((name) => valueOf(styles, name));
  }

  function elementsOfThePressable() {
    return pressed.map((element) => {
      const index = read.indexOf(element);
      return index === -1 ? null : index;
    });
  }

  function middleOf(index) {
    const element = pressed[index];
    const { left, top, width, height } = element.getBoundingClientRect();
    const at = { x: left + width / 2, y: top + height / 2 };
    return { at, shown: document.elementFromPoint(at.x, at.y) };
  }

  function isCovered(index) {
    return { is_covered: !pressed[index].contains(middleOf(index).shown) };
  }

  function chainToHover(index) {
    const { at, shown } = middleOf(index);
    const chain = [];
    for (let one = shown; one !== null; one = one.parentElement)
      chain.unshift(one);
    hovered = { at, shown, chain };
    return chain;
  }

  function mouseEvent(kind, { at, bubbles }) {
    const told = {
      bubbles,
      cancelable: bubbles,
      composed: true,
      view: window,
      clientX: at.x,
      clientY: at.y,
      screenX: at.x,
      screenY: at.y,
      pointerId: 1,
      pointerType: "mouse",
      isPrimary: true,
    };
    return kind.startsWith("pointer")
      ? new PointerEvent(kind, told)
      : new MouseEvent(kind, told);
  }

  function enter() {
    const { at, shown, chain } = hovered;
    const toTheElement = (kind) =>
      shown.dispatchEvent(mouseEvent(kind, { at, bubbles: true }));
    const toEach = (kind) => {
      for (const one of chain)
        one.dispatchEvent(mouseEvent(kind, { at, bubbles: false }));
    };
    toTheElement("pointerover");
    toEach("pointerenter");
    toTheElement("mouseover");
    toEach("mouseenter");
    toTheElement("pointermove");
    toTheElement("mousemove");
    endTheAnimations();
    return true;
  }

  function leave() {
    const { shown, chain } = hovered;
    const at = { x: -1, y: -1 };
    const toTheElement = (kind) =>
      shown.dispatchEvent(mouseEvent(kind, { at, bubbles: true }));
    const toEach = (kind) => {
      for (const one of chain.toReversed())
        one.dispatchEvent(mouseEvent(kind, { at, bubbles: false }));
    };
    toTheElement("pointerout");
    toEach("pointerleave");
    toTheElement("mouseout");
    toEach("mouseleave");
    hovered = undefined;
    endTheAnimations();
    return true;
  }

  const parts = [null, "::before", "::after"];

  function sumOf(text) {
    let sum = 2166136261;
    for (let at = 0; at < text.length; at += 1)
      sum = Math.imul(sum ^ text.charCodeAt(at), 16777619);
    return (sum >>> 0).toString(16);
  }

  function drawnOn(canvas) {
    try {
      return sumOf(canvas.toDataURL());
    } catch {
      return "unread";
    }
  }

  function textIn(element) {
    if (element.matches(fieldsWithAText)) return inOneLine(element.value);
    let text = "";
    for (const node of element.childNodes)
      if (node.nodeType === Node.TEXT_NODE) text += node.data;
    return inOneLine(text);
  }

  function rowOf(element, part) {
    const styles = getComputedStyle(element, part);
    const isDrawn = () => styles.content !== "none" && styles.display !== "none";
    if (part !== null && !isDrawn()) return undefined;
    const values = held.names.map((name) => valueOf(styles, name));
    if (part === null) {
      const { left, top, width, height } = rounded(
        element.getBoundingClientRect(),
      );
      const drawn = element.localName === "canvas" ? drawnOn(element) : "";
      return { box: [left, top, width, height], cells: [textIn(element), ...values, drawn] };
    }
    return {
      size: `${styles.width} ${styles.height}`,
      cells: [styles.content, ...values, ""],
    };
  }

  function reading() {
    endTheAnimations();
    const rows = new Map();
    const add = (element) => {
      rows.set(
        element,
        parts.map((part) => rowOf(element, part)),
      );
      for (const child of element.children)
        if (
          child.checkVisibility() ||
          getComputedStyle(child).display === "contents"
        )
          add(child);
    };
    add(document.body);
    return rows;
  }

  function holdTheRest(names) {
    held = { names };
    held.atRest = reading();
    return true;
  }

  function boxOf(row, corner) {
    if (row.box === undefined) return row.size;
    const [left, top, width, height] = row.box;
    return `${left - corner.left} ${top - corner.top} ${width} ${height}`;
  }

  function cellsOf(row, corner) {
    return row === undefined ? [] : [boxOf(row, corner), ...row.cells];
  }

  function changesBetween(rest, under, corners) {
    const names = ["box", "text", ...held.names, "canvas"];
    const changes = [];
    const tell = (element, rows) => {
      parts.forEach((part, at) => {
        const before = cellsOf(rows.rest?.[at], corners.rest);
        const after = cellsOf(rows.under?.[at], corners.under);
        const values = [];
        names.forEach((name, place) => {
          const [one, other] = [before[place] ?? null, after[place] ?? null];
          if (one !== other) values.push([name, one, other]);
        });
        if (values.length > 0)
          changes.push({ tag: element.localName, part: part ?? "", values });
      });
    };
    for (const [element, rows] of under)
      tell(element, { rest: rest.get(element), under: rows });
    for (const [element, rows] of rest)
      if (!under.has(element)) tell(element, { rest: rows });
    return changes;
  }

  function cornerIn(rows, element) {
    const box = rows.get(element)?.[0]?.box;
    if (box !== undefined) return { left: box[0], top: box[1] };
    return rounded(element.getBoundingClientRect());
  }

  function changesUnder(index) {
    const element = pressed[index];
    const under = reading();
    const corners = {
      rest: cornerIn(held.atRest, element),
      under: cornerIn(under, element),
    };
    return changesBetween(held.atRest, under, corners);
  }

  function differsFromTheRest() {
    const corner = { left: 0, top: 0 };
    const corners = { rest: corner, under: corner };
    return changesBetween(held.atRest, reading(), corners).length > 0;
  }

  return {
    beginARound,
    changesOfTheRound,
    still,
    measure,
    facts,
    elements,
    places: (asked) => asked.map(placesOfWords),
    pressable,
    stylesOf,
    elementsOfThePressable,
    isCovered,
    chainToHover,
    enter,
    leave,
    holdTheRest,
    changesUnder,
    differsFromTheRest,
  };
})())
