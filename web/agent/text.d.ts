/** The build puts these files in the page as text. */
declare module "*.md" {
  const text: string;
  export default text;
}
