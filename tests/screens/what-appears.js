ObjC.import("CoreGraphics");
ObjC.import("AppKit");

const ownersOfDialogs =
  /SecurityAgent|UserNotificationCenter|universalAccessAuthWarn|CoreServicesUIAgent/;

function run(pids) {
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
}
