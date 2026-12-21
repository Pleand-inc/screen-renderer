interface WindowOfMacos {
  kCGWindowOwnerPID: number;
  kCGWindowOwnerName: string;
  kCGWindowIsOnscreen?: boolean;
}

interface RunningApp {
  activationPolicy: number | string;
  processIdentifier: number;
}

interface ListOfMacos<Item> {
  js: Item[];
}

declare const ObjC: {
  import: (framework: string) => void;
  castRefToObject: <Item>(list: ListOfMacos<Item>) => ListOfMacos<Item>;
  deepUnwrap: <Item>(list: ListOfMacos<Item>) => Item[];
  unwrap: <Item>(list: ListOfMacos<Item>) => Item[];
};

declare const $: {
  kCGWindowListOptionAll: number;
  CGWindowListCopyWindowInfo: (
    option: number,
    window: number,
  ) => ListOfMacos<WindowOfMacos>;
  NSWorkspace: {
    sharedWorkspace: { runningApplications: ListOfMacos<RunningApp> };
  };
};

ObjC.import("CoreGraphics");
ObjC.import("AppKit");

const ownersOfDialogs =
  /SecurityAgent|UserNotificationCenter|universalAccessAuthWarn|CoreServicesUIAgent/;

const whatAppearsOf = (pids: readonly string[]) => {
  const engines = new Set(pids.map(Number));
  const listed = $.CGWindowListCopyWindowInfo($.kCGWindowListOptionAll, 0);
  const windows = ObjC.deepUnwrap(ObjC.castRefToObject(listed));
  const running = $.NSWorkspace.sharedWorkspace.runningApplications;
  const inTheDock = ObjC.unwrap(running).filter(
    (app) =>
      Number(app.activationPolicy) === 0 && engines.has(app.processIdentifier),
  );
  const ofTheEngine = windows.filter((window) =>
    engines.has(window.kCGWindowOwnerPID),
  );
  const dialogs = windows.filter(
    (window) =>
      window.kCGWindowIsOnscreen &&
      ownersOfDialogs.test(window.kCGWindowOwnerName),
  );
  return [ofTheEngine.length, inTheDock.length, dialogs.length].join(" ");
};

Object.assign(globalThis, { run: whatAppearsOf });
