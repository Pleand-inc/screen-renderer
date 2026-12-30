interface FirstValue {
  namespace: string | null;
  name: string | null;
  oldValue: string | null;
}

interface Round {
  added: number;
  firsts: Map<Node, Map<string, FirstValue>>;
}

interface Point {
  x: number;
  y: number;
}

interface Hover {
  at: Point;
  shown: Element | null;
  chain: Element[];
}

interface Letter {
  letter: string;
  node: Text;
  start: number;
  end: number;
}

interface Word {
  text: string;
  first: Pick<Letter, "node" | "start">;
  last: Pick<Letter, "node" | "end">;
}

interface WordsAsked {
  element: number;
  from: number;
  to: number;
}

interface RowOfAnElement {
  box: readonly [left: number, top: number, width: number, height: number];
  cells: string[];
}

interface RowOfAPart {
  size: string;
  cells: string[];
}

type Row = RowOfAnElement | RowOfAPart;

type Rows = Map<Element, (Row | undefined)[]>;

interface Held {
  names: readonly string[];
  atRest: Rows;
}

type Corner = Pick<DOMRect, "left" | "top">;

interface AtRestAndUnder<Item> {
  rest: Item;
  under: Item;
}

interface Change {
  tag: string;
  part: string;
  values: [name: string, before: string | null, after: string | null][];
}

window.reader ??= (() => {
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
    "[role=button]",
    "[role=link]",
    "[role=tab]",
    "[role=menuitem]",
    "[role=option]",
    "[role=checkbox]",
    "[role=radio]",
    "[role=switch]",
  ].join(", ");
  const read = new Array<Element>();
  const pressed = new Array<Element>();
  let hovered: Hover | undefined;
  let held: Held | undefined;

  function isText(node: Node): node is Text {
    return node.nodeType === Node.TEXT_NODE;
  }

  function isElement(node: Node): node is Element {
    return node.nodeType === Node.ELEMENT_NODE;
  }

  function isAFieldWithAText(
    element: Element,
  ): element is HTMLInputElement | HTMLTextAreaElement {
    return element.matches(fieldsWithAText);
  }

  function isASelect(element: Element): element is HTMLSelectElement {
    return element.localName === "select";
  }

  function isACanvas(element: Element): element is HTMLCanvasElement {
    return element.localName === "canvas";
  }

  function elementAt(among: readonly Element[], place: number) {
    const element = among[place];
    if (element === undefined)
      throw new RangeError(`no element was read at ${place}`);
    return element;
  }

  function theHovered() {
    if (hovered === undefined || hovered.shown === null)
      throw new Error("no element is hovered");
    return { ...hovered, shown: hovered.shown };
  }

  function theHeld() {
    if (held === undefined) throw new Error("no page at rest is held");
    return held;
  }

  function inOneLine(text: string | null | undefined) {
    return (text ?? "").replaceAll(/\s+/g, " ").trim();
  }

  function nameOf(element: Element) {
    return inOneLine(element.textContent).slice(0, 40);
  }

  function rounded({
    top,
    left,
    width,
    height,
  }: Pick<DOMRect, "top" | "left" | "width" | "height">) {
    return {
      top: Math.round(top),
      left: Math.round(left),
      width: Math.round(width),
      height: Math.round(height),
    };
  }

  let round: Round | undefined;
  let watching: MutationObserver | undefined;

  function noteTheRound(records: readonly MutationRecord[]) {
    if (round === undefined) return;
    for (const record of records) {
      if (record.type === "childList") {
        round.added += 1;
        continue;
      }
      const { target, attributeNamespace, attributeName, oldValue } = record;
      const values = round.firsts.get(target) ?? new Map<string, FirstValue>();
      const key = `${attributeNamespace} ${attributeName}` as const;
      if (!values.has(key))
        values.set(key, {
          namespace: attributeNamespace,
          name: attributeName,
          oldValue,
        });
      round.firsts.set(target, values);
    }
  }

  function valueNow(target: Node, { namespace, name }: FirstValue) {
    if (name === null) return target.nodeValue;
    return isElement(target) ? target.getAttributeNS(namespace, name) : null;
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
    return new Promise<boolean>((resolve) => {
      requestAnimationFrame(() => {
        resolve(true);
      });
    });
  }

  function changesOfTheRound() {
    if (round === undefined || watching === undefined) return 1;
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

  let hidingTheCaret: CSSStyleSheet | undefined;

  function hideTheCaret() {
    if (hidingTheCaret !== undefined) return;
    hidingTheCaret = new CSSStyleSheet();
    hidingTheCaret.replaceSync("* { caret-color: transparent !important }");
    document.adoptedStyleSheets.push(hidingTheCaret);
  }

  function scrollsInTheWindow(element: Element) {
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
    const all = [...document.querySelectorAll("*")];
    const feet = all
      .filter((element) => element.checkVisibility())
      .map((element) => element.getBoundingClientRect())
      .filter(({ width, height }) => width > 0 && height > 0)
      .map(({ bottom }) => bottom);
    const foot = feet.reduce((most, one) => Math.max(most, one), 1);
    return {
      height: Math.min(innerHeight, Math.ceil(foot)),
      window: innerHeight,
      is_too_high: all.some(scrollsInTheWindow),
    };
  }

  let below = new Map<Node, number>();
  let withTheWindow = new WeakSet<Node>();

  function isShown(element: Element) {
    return element.checkVisibility({ visibilityProperty: true });
  }

  function* drawnFeet() {
    for (const element of document.querySelectorAll("*"))
      if (element.childElementCount === 0 && isShown(element)) {
        const { width, height, bottom } = element.getBoundingClientRect();
        if (width > 0 && height > 0) yield [element, bottom] as const;
      }
    const texts = document.createTreeWalker(
      document.documentElement,
      NodeFilter.SHOW_TEXT,
    );
    const range = document.createRange();
    for (let text = texts.nextNode(); text !== null; text = texts.nextNode())
      if (
        text.nodeValue?.trim() !== "" &&
        text.parentElement !== null &&
        isShown(text.parentElement)
      ) {
        range.selectNodeContents(text);
        const { width, height, bottom } = range.getBoundingClientRect();
        if (width > 0 && height > 0) yield [text, bottom] as const;
      }
  }

  function measure(first: boolean) {
    if (first) {
      below = new Map();
      withTheWindow = new WeakSet();
    }
    const now = new Map<Node, number>();
    for (const [drawn, bottom] of drawnFeet()) {
      const past = Math.round(bottom) - innerHeight;
      if (past > 0) now.set(drawn, past);
    }
    let earlierFits = below.size > 0;
    for (const [drawn, past] of below)
      if (now.get(drawn) === past) withTheWindow.add(drawn);
      else earlierFits = false;
    for (const drawn of now.keys())
      if (withTheWindow.has(drawn)) now.delete(drawn);
    below = now;
    const lowest = [...now.values()].reduce(
      (most, one) => Math.max(most, one),
      0,
    );
    return {
      foot: now.size === 0 ? 0 : innerHeight + lowest,
      below: now.size > 0,
      scrolls: [...document.querySelectorAll("*")].some(scrollsInTheWindow),
      earlier_fits: earlierFits,
    };
  }

  function whereItEnded(asked: URL) {
    const { href, origin, pathname, search } = location;
    if (
      origin === asked.origin &&
      pathname === asked.pathname &&
      search === asked.search
    )
      return null;
    return href.startsWith(`${asked.origin}/`) ? pathname + search : href;
  }

  function facts(requested: string) {
    return {
      title: document.title,
      ended_at: whereItEnded(new URL(requested, location.origin)),
    };
  }

  function ownLettersOf(element: Element) {
    const letters = new Array<Letter | undefined>();
    for (const node of element.childNodes)
      if (isText(node))
        for (const { 0: letter, index } of node.data.matchAll(/[^]/gu))
          letters.push({
            letter,
            node,
            start: index,
            end: index + letter.length,
          });
      else if (isElement(node)) letters.push(undefined);
    return letters;
  }

  function wordsOf(element: Element) {
    const words = new Array<Word>();
    let word: Word | undefined;
    for (const own of ownLettersOf(element)) {
      if (own === undefined || /\s/.test(own.letter)) {
        word = undefined;
        continue;
      }
      const { letter, node, start, end } = own;
      if (word === undefined) {
        word = { text: "", first: { node, start }, last: { node, end } };
        words.push(word);
      }
      word.text += letter;
      word.last = { node, end };
    }
    return words;
  }

  function ownTextOf(element: Element) {
    if (isAFieldWithAText(element))
      return inOneLine(element.value || element.placeholder);
    if (isASelect(element))
      return inOneLine(element.selectedOptions[0]?.textContent);
    return wordsOf(element)
      .map(({ text }) => text)
      .join(" ");
  }

  function standsInALine(node: Node) {
    return (
      isText(node) ||
      (isElement(node) &&
        node.localName !== "svg" &&
        getComputedStyle(node).display.startsWith("inline"))
    );
  }

  function linesOf(rects: readonly DOMRect[]) {
    const lines = new Array<[DOMRect, ...DOMRect[]]>();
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

  function linesOfTheTextIn(element: Element, own: string) {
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

  function borderOf(styles: CSSStyleDeclaration) {
    const sides = ["top", "right", "bottom", "left"].map((side) =>
      styles.getPropertyValue(`border-${side}-width`) === "0px"
        ? "none"
        : styles.getPropertyValue(`border-${side}`),
    );
    return (new Set(sides).size === 1 ? sides.slice(0, 1) : sides).join(" / ");
  }

  function valueOf(styles: CSSStyleDeclaration, name: string) {
    if (name === "border") return borderOf(styles);
    const value = styles.getPropertyValue(name);
    return ["margin", "grid-template-columns"].includes(name)
      ? value.replaceAll(
          /[\d.]+px/g,
          (pixels) => `${Math.round(parseFloat(pixels))}px` as const,
        )
      : value;
  }

  function pixelsOutOfTheElementAround(
    element: Element,
    { position, display }: CSSStyleDeclaration,
  ) {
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

  function overflowOf(
    element: Element,
    styles: CSSStyleDeclaration,
    holdsOneThatOverflows: boolean,
  ) {
    const wider =
      styles.display === "inline" || holdsOneThatOverflows
        ? 0
        : element.scrollWidth - element.clientWidth;
    const most = Math.round(
      Math.max(wider, pixelsOutOfTheElementAround(element, styles)),
    );
    return most > 1 ? most : 0;
  }

  function headingIn(element: Element) {
    const headings = ":is(h1, h2, h3, h4, h5, h6)";
    return element.querySelector(
      `:scope > ${headings}, :scope > :is(div, header):first-child > ${headings}`,
    );
  }

  function isLaidOut(element: Element) {
    return (
      element.checkVisibility() ||
      getComputedStyle(element).display === "contents"
    );
  }

  function elementsLaidOutIn(element: Element) {
    return ["svg", "select"].includes(element.localName)
      ? []
      : [...element.children].filter(isLaidOut);
  }

  function toldOf(
    element: Element,
    styles: CSSStyleDeclaration,
    names: readonly string[],
  ) {
    const own = ownTextOf(element);
    return {
      tag: element.localName,
      text: nameOf(element) || own.slice(0, 40),
      own,
      place: rounded(element.getBoundingClientRect()),
      ...linesOfTheTextIn(element, own),
      styles: names.map((name) => valueOf(styles, name)),
      overflow: 0,
    };
  }

  interface Told extends ReturnType<typeof toldOf> {
    parent: number | null;
    heading: string;
  }

  function elements(names: readonly string[]) {
    const found = new Array<Told>();
    read.length = 0;
    const add = (element: Element, parent: number | null, above: string) => {
      const styles = getComputedStyle(element);
      const title = headingIn(element);
      const heading = title === null ? above : nameOf(title);
      const place = read.push(element) - 1;
      const told = { ...toldOf(element, styles, names), parent, heading };
      found.push(told);
      let holdsOneThatOverflows = false;
      for (const child of elementsLaidOutIn(element))
        if (add(child, place, heading)) holdsOneThatOverflows = true;
      told.overflow = overflowOf(element, styles, holdsOneThatOverflows);
      return holdsOneThatOverflows || told.overflow > 0;
    };
    add(document.body, null, "");
    return found;
  }

  function screen(names: readonly string[]) {
    return {
      title: document.title,
      address: location.pathname + location.search,
      has_one_pixel_for_each: devicePixelRatio === 1,
      elements: elements(names),
    };
  }

  function placeOfTheLine(rects: readonly DOMRect[]) {
    const left = Math.min(...rects.map((rect) => rect.left));
    const top = Math.min(...rects.map((rect) => rect.top));
    const right = Math.max(...rects.map((rect) => rect.right));
    const bottom = Math.max(...rects.map((rect) => rect.bottom));
    return rounded({ left, top, width: right - left, height: bottom - top });
  }

  function placesOfWords({ element: place, from, to }: WordsAsked) {
    const element = elementAt(read, place);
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

  function hasTheHand(element: Element) {
    return getComputedStyle(element).cursor === "pointer";
  }

  function takesTheFocus(element: Element) {
    return (
      element.hasAttribute("tabindex") &&
      "tabIndex" in element &&
      Number(element.tabIndex) >= 0
    );
  }

  function isOneThatCanBePressed(element: Element) {
    const { width, height } = element.getBoundingClientRect();
    if (width === 0 || height === 0 || element.matches(":disabled"))
      return false;
    const above = element.parentElement;
    return (
      element.matches(canBePressed) ||
      takesTheFocus(element) ||
      (hasTheHand(element) && (above === null || !hasTheHand(above)))
    );
  }

  function pressable(names: readonly string[]) {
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

  function stylesOf(index: number, names: readonly string[]) {
    const styles = getComputedStyle(elementAt(pressed, index));
    return names.map((name) => valueOf(styles, name));
  }

  function elementsOfThePressable() {
    return pressed.map((element) => {
      const index = read.indexOf(element);
      return index === -1 ? null : index;
    });
  }

  function middleOf(element: Element) {
    const { left, top, width, height } = element.getBoundingClientRect();
    const at = { x: left + width / 2, y: top + height / 2 } satisfies Point;
    return { at, shown: document.elementFromPoint(at.x, at.y) };
  }

  function isCovered(index: number) {
    const element = elementAt(pressed, index);
    return { is_covered: !element.contains(middleOf(element).shown) };
  }

  function chainToHover(index: number) {
    const { at, shown } = middleOf(elementAt(pressed, index));
    const chain = new Array<Element>();
    for (let one = shown; one !== null; one = one.parentElement)
      chain.unshift(one);
    hovered = { at, shown, chain };
    return chain;
  }

  function mouseEvent(
    kind: string,
    { at, bubbles }: { at: Point; bubbles: boolean },
  ) {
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
    } satisfies PointerEventInit;
    return kind.startsWith("pointer")
      ? new PointerEvent(kind, told)
      : new MouseEvent(kind, told);
  }

  function enter() {
    const { at, shown, chain } = theHovered();
    const toTheElement = (kind: string) =>
      shown.dispatchEvent(mouseEvent(kind, { at, bubbles: true }));
    const toEach = (kind: string) => {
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
    const { shown, chain } = theHovered();
    const at = { x: -1, y: -1 } satisfies Point;
    const toTheElement = (kind: string) =>
      shown.dispatchEvent(mouseEvent(kind, { at, bubbles: true }));
    const toEach = (kind: string) => {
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

  function sumOf(text: string) {
    let sum = 2166136261;
    for (let at = 0; at < text.length; at += 1)
      sum = Math.imul(sum ^ text.charCodeAt(at), 16777619);
    return (sum >>> 0).toString(16);
  }

  function drawnOn(canvas: HTMLCanvasElement) {
    try {
      return sumOf(canvas.toDataURL());
    } catch {
      return "unread";
    }
  }

  function textIn(element: Element) {
    if (isAFieldWithAText(element)) return inOneLine(element.value);
    let text = "";
    for (const node of element.childNodes) if (isText(node)) text += node.data;
    return inOneLine(text);
  }

  function rowOfThePart(styles: CSSStyleDeclaration, names: readonly string[]) {
    if (styles.content === "none" || styles.display === "none")
      return undefined;
    return {
      size: `${styles.width} ${styles.height}` as const,
      cells: [
        styles.content,
        ...names.map((name) => valueOf(styles, name)),
        "",
      ],
    } satisfies RowOfAPart;
  }

  function rowOfTheElement(element: Element, names: readonly string[]) {
    const styles = getComputedStyle(element);
    const values = names.map((name) => valueOf(styles, name));
    const { left, top, width, height } = rounded(
      element.getBoundingClientRect(),
    );
    const drawn = isACanvas(element) ? drawnOn(element) : "";
    return {
      box: [left, top, width, height],
      cells: [textIn(element), ...values, drawn],
    } satisfies RowOfAnElement;
  }

  function reading(names: readonly string[]) {
    endTheAnimations();
    const rows = new Map() satisfies Rows;
    const add = (element: Element) => {
      rows.set(
        element,
        parts.map((part) =>
          part === null
            ? rowOfTheElement(element, names)
            : rowOfThePart(getComputedStyle(element, part), names),
        ),
      );
      for (const child of element.children) if (isLaidOut(child)) add(child);
    };
    add(document.body);
    return rows;
  }

  function holdTheRest(names: readonly string[]) {
    held = { names, atRest: reading(names) };
    return true;
  }

  function boxOf(row: Row, corner: Corner) {
    if ("size" in row) return row.size;
    const [left, top, width, height] = row.box;
    return `${left - corner.left} ${top - corner.top} ${width} ${height}` as const;
  }

  function cellsOf(row: Row | undefined, corner: Corner) {
    return row === undefined ? [] : [boxOf(row, corner), ...row.cells];
  }

  function changesFromTheRest(under: Rows, corners: AtRestAndUnder<Corner>) {
    const { names: styles, atRest: rest } = theHeld();
    const names = ["box", "text", ...styles, "canvas"];
    const changes = new Array<Change>();
    const tell = (element: Element) => {
      parts.forEach((part, at) => {
        const before = cellsOf(rest.get(element)?.[at], corners.rest);
        const after = cellsOf(under.get(element)?.[at], corners.under);
        const values = new Array<Change["values"][number]>();
        names.forEach((name, place) => {
          const [one, other] = [before[place] ?? null, after[place] ?? null];
          if (one !== other) values.push([name, one, other]);
        });
        if (values.length > 0)
          changes.push({ tag: element.localName, part: part ?? "", values });
      });
    };
    for (const element of under.keys()) tell(element);
    for (const element of rest.keys()) if (!under.has(element)) tell(element);
    return changes;
  }

  function cornerIn(rows: Rows, element: Element) {
    const row = rows.get(element)?.[0];
    if (row !== undefined && "box" in row)
      return { left: row.box[0], top: row.box[1] };
    return rounded(element.getBoundingClientRect());
  }

  function changesUnder(index: number) {
    const element = elementAt(pressed, index);
    const { names, atRest } = theHeld();
    const under = reading(names);
    return changesFromTheRest(under, {
      rest: cornerIn(atRest, element),
      under: cornerIn(under, element),
    });
  }

  function differsFromTheRest() {
    const corner = { left: 0, top: 0 } satisfies Corner;
    const under = reading(theHeld().names);
    return (
      changesFromTheRest(under, { rest: corner, under: corner }).length > 0
    );
  }

  return {
    beginARound,
    changesOfTheRound,
    still,
    measure,
    facts,
    elements,
    screen,
    places: (asked: readonly WordsAsked[]) => asked.map(placesOfWords),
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
})();
