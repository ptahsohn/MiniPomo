import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useAppDispatch } from "hooks/storeHooks";
import { setUpdateState } from "store/update";
import { hasEngine } from "timer/engineClient";

export type UpdateStatus =
  | "idle"
  | "checking"
  | "upToDate"
  | "available"
  | "downloading"
  | "ready"
  | "installing"
  | "checkFailed"
  | "downloadFailed"
  | "installFailed";

/** Mirrors `UpdateState` in app/tauri/src/updater.rs. */
export type UpdateState = {
  status: UpdateStatus;
  version: string | null;
  /** Size of the download in bytes, when known. */
  size: number | null;
  received: number;
};

export const RELEASES_LINK =
  "https://github.com/ptahsohn/MiniPomo/releases";

const run = (command: string, args?: Record<string, unknown>) => {
  if (hasEngine()) invoke(command, args).catch(console.error);
};

export const updates = {
  setAuto: (auto: boolean) => run("update_set_auto", { auto }),
  check: () => run("update_check"),
  download: () => run("update_download"),
  cancel: () => run("update_cancel"),
  restart: () => run("update_restart"),
};

/** Keeps this window's copy of the update state current. */
export function useUpdateState() {
  const dispatch = useAppDispatch();

  useEffect(() => {
    if (!hasEngine()) return;
    let newer = false;
    const unlisten = listen<UpdateState>(
      "updater://state",
      ({ payload }) => {
        newer = true;
        dispatch(setUpdateState(payload));
      }
    );
    // Listening first, so nothing is missed between the answer and the events.
    unlisten
      .then(() => invoke<UpdateState>("update_get_state"))
      .then((state) => {
        if (!newer) dispatch(setUpdateState(state));
      })
      .catch(console.error);
    return () => {
      unlisten.then((f) => f());
    };
  }, [dispatch]);
}

/** Whether there is a version to tell the person about. */
export function hasNews(update: UpdateState, skipped: string): boolean {
  return (
    update.version !== null &&
    // Skipping hides the offer, not a download that was asked for.
    !(update.status === "available" && update.version === skipped)
  );
}

/** "3.4", in megabytes. */
export const megabytes = (bytes: number) =>
  (bytes / 1_000_000).toFixed(1);

/** 0 to 100, or null when the size isn't known. */
export function percent({
  received,
  size,
}: UpdateState): number | null {
  if (!size) return null;
  return Math.min(100, Math.round((received / size) * 100));
}
