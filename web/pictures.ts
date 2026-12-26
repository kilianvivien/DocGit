// The files of the pictures. The text only names them, by the hash that the core gives.

export type Picture = {
  asset: string;
  /** On the page, in twentieths of a point. */
  width: number;
  height: number;
  alt?: string;
};
type Ask = (request: object, bytes?: ArrayBuffer) => Promise<any>;

/** The largest file that the core keeps. */
const LIMIT = 10 * 2 ** 20;
const files = new Map<string, Promise<Blob | undefined>>();
const places = new Map<string, Promise<string | undefined>>();
let ask: Ask;
export const connect = (to: Ask) => void (ask = to);

function file(asset: string) {
  let found = files.get(asset);
  if (!found) {
    found = ask({ do: "asset", asset }).then(({ bytes }) => {
      if (bytes) return new Blob([bytes]);
      // It may come later, with another project.
      files.delete(asset);
      places.delete(asset);
    });
    files.set(asset, found);
  }
  return found;
}
/** Where an `img` finds a picture. */
export function source(asset: string) {
  let found = places.get(asset);
  if (!found) {
    found = file(asset).then((blob) => blob && URL.createObjectURL(blob));
    places.set(asset, found);
  }
  return found;
}
/** Whether a picture has been seen here, so that it can go to another project. */
export const known = (asset: string) => files.has(asset);
/** A pasted picture may come from another project. */
export async function bring(asset: string) {
  const bytes = await (await file(asset))?.arrayBuffer();
  if (bytes) await ask({ do: "picture" }, bytes);
}

/** A camera held sideways notes it beside the picture. Not every program looks there. */
function turned(bytes: DataView) {
  let at = 2;
  while (at + 12 < bytes.byteLength && bytes.getUint8(at) === 0xff) {
    const size = bytes.getUint16(at + 2);
    if (
      bytes.getUint8(at + 1) === 0xe1 &&
      bytes.getUint32(at + 4) === 0x45786966
    ) {
      const start = at + 10;
      const little = bytes.getUint16(start) === 0x4949;
      const list = start + bytes.getUint32(start + 4, little);
      if (list + 2 > bytes.byteLength) return false;
      const count = bytes.getUint16(list, little);
      for (let i = 0; i < count; i++) {
        const entry = list + 2 + i * 12;
        if (entry + 12 > bytes.byteLength) return false;
        if (bytes.getUint16(entry, little) === 0x0112)
          return bytes.getUint16(entry + 8, little) !== 1;
      }
      return false;
    }
    at += 2 + size;
  }
  return false;
}

/** A PNG or a JPEG goes in as it is. Any other picture that opens here is written as one. */
async function ready(chosen: Blob): Promise<ArrayBuffer | undefined> {
  const bytes = await chosen.arrayBuffer();
  const view = new DataView(bytes);
  const png = bytes.byteLength > 24 && view.getUint32(0) === 0x89504e47;
  const jpeg = bytes.byteLength > 24 && view.getUint16(0) === 0xffd8;
  if (png || (jpeg && !turned(view))) return bytes;
  const image = await createImageBitmap(chosen).catch(() => undefined);
  if (!image) return;
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [image.width, image.height];
  canvas.getContext("2d")!.drawImage(image, 0, 0);
  const written = await new Promise<Blob | null>((done) =>
    canvas.toBlob(done, jpeg ? "image/jpeg" : "image/png", 0.95),
  );
  return written?.arrayBuffer();
}

/** Keep a picture in the project. An error is a word for the person. */
export async function add(
  chosen: Blob,
): Promise<Picture | "picture" | "large"> {
  const bytes = await ready(chosen).catch(() => undefined);
  if (!bytes) return "picture";
  if (bytes.byteLength > LIMIT) return "large";
  const kept = new Blob([bytes]);
  const { asset, width, height, error } = await ask({ do: "picture" }, bytes);
  if (error || !asset) return "picture";
  files.set(asset, Promise.resolve(kept));
  return { asset, width, height };
}
