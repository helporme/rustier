import wasmUrl from './processor.js?rustier&url'
import processorUrl from './processor.js?worker&url'

const button = document.querySelector('button')
const frequency = document.querySelector('#frequency')
const status = document.querySelector('[role=status]')
let context
let node

frequency.oninput = () => {
  document.querySelector('output').value = frequency.value
  node?.port.postMessage(frequency.valueAsNumber)
}

button.onclick = async () => {
  button.disabled = true
  status.textContent = ''
  try {
    if (!context) {
      context = new AudioContext()
      const [module] = await Promise.all([
        WebAssembly.compileStreaming(fetch(wasmUrl)),
        context.audioWorklet.addModule(processorUrl),
        context.resume(),
      ])
      node = new AudioWorkletNode(context, 'tone', {
        processorOptions: { module, frequency: frequency.valueAsNumber },
      })
      node.onprocessorerror = () => { status.textContent = 'Audio processor failed.' }
      node.connect(context.destination)
    } else if (context.state === 'running') {
      await context.suspend()
    } else {
      await context.resume()
    }
    button.textContent = context.state === 'running' ? 'Pause' : 'Play'
  } catch (error) {
    status.textContent = error.message
    await context?.close()
    context = node = undefined
  } finally {
    button.disabled = false
  }
}
