// Utfør en endring i motoren og vis resultatet.
import { coalescing } from "../backend/queue";
import { fail } from "./fail";
import { refresh } from "./snapshot";

/** Utfør en endring i motoren og vis resultatet. */
export async function change<T>(action: Promise<T>, show = refresh): Promise<T | undefined> {
  try {
    const result = await action;
    await show();
    return result;
  } catch (reason) {
    fail(reason);
    return undefined;
  }
}

/** Sender bare den nyeste verdien når forrige kall er ferdig og vist; til dra-bevegelser. */
export const latest = <A extends unknown[]>(send: (...args: A) => Promise<unknown>) =>
  coalescing((...args: A) => change(send(...args)));
