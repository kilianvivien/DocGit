// The documents that DocGit reads, by their ending. The core and the reader have the same list,
// and a test compares them.
export const others = (
  "doc rtf pdf epub pptx pptm ppsx ppsm ppt pps pot xlsx xlsm xlsb xls ods odp csv " +
  "tsv tab"
).split(" ");
const ending = (name: string) => /[^.]+$/.exec(name)?.[0].toLowerCase() ?? "";
/** Read by the reader, which only knows how to turn them into a text of DocGit. */
export const other = (name: string) =>
  name.includes(".") && others.includes(ending(name));
/** What a dialog offers. */
export const accepted = "docx docm dotx odt md markdown txt"
  .split(" ")
  .concat(others)
  .map((end) => "." + end)
  .join();
