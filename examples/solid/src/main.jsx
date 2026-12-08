import { render } from '@solidjs/web';
import { rs } from 'rustier';

function App() {
  const greeting = rs`String::from("Hello, world!")`;
  return <h1>{greeting}</h1>;
}

render(() => <App />, document.getElementById('app'));
