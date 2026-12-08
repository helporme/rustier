import { rs } from 'rustier';

export default function Greeting() {
  const greeting = rs`String::from("hello from client")`;
  return <p>{greeting}</p>;
}
