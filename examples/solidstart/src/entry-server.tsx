import { createHandler, StartServer } from '@solidjs/start/server';
import { rs } from 'rustier';

export default createHandler(() => (
  <StartServer document={({ assets, children, scripts }) => (
    <html lang="en">
      <head><title>Rustier + SolidStart</title>{assets}</head>
      <body>
        <h1>{rs`String::from("Hello from server")`}</h1>
        <div id="app">{children}</div>
        {scripts}
      </body>
    </html>
  )} />
));
