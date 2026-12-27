// Earlier conversations in a browser. On the desktop the host keeps them. Both keep them only on
// this device, and forget them with the project.
import type { Kept } from "./chat.js";

const place = (file: string) => "docgit-chats:" + file;
const MOST = 10;
function read(file: string): Kept[] {
  try {
    const all = JSON.parse(localStorage.getItem(place(file)) ?? "[]");
    return Array.isArray(all) ? all : [];
  } catch {
    return [];
  }
}
function write(file: string, all: Kept[]) {
  // A browser gives little room. Older ones go before the newest is lost.
  for (; all.length; all = all.slice(0, -1))
    try {
      return localStorage.setItem(place(file), JSON.stringify(all));
    } catch {}
  forgetChats(file);
}
export function forgetChats(file: string) {
  try {
    localStorage.removeItem(place(file));
  } catch {}
}
/** The same actions as those of the desktop host. */
export async function shelf(action: string, { file, chat }: any) {
  const all = read(file);
  if (action === "agentChats") return { chats: all };
  if (action === "agentKeep")
    write(
      file,
      [chat, ...all.filter(({ id }) => id !== chat.id)].slice(0, MOST),
    );
  else if (action === "agentForget")
    write(
      file,
      all.filter(({ id }) => chat !== null && id !== chat),
    );
  else return { error: "unknown" };
  return {};
}
