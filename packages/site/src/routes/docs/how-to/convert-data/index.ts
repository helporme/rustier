import { rs } from 'rustier';

const input = { displayName: 'Ada', enabled: false };
const updated = rs`playground::enable(${input})`;
console.log(updated.displayName, updated.enabled); // Ada true
