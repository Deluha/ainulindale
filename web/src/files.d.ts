// Files that the build puts into a script as they are.

declare module "*.song" {
  const bytes: Uint8Array;
  export default bytes;
}
declare module "*.sha256" {
  const text: string;
  export default text;
}
