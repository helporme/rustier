<script setup lang="ts">
import { rs } from 'rustier';

const serverGreeting = useState<string>('server-greeting', () => {
  if (import.meta.server) return rs`String::from("Hello from server")`;
});
const clientGreeting = ref('');
onMounted(() => {
  clientGreeting.value = rs`String::from("hello from client")`;
});
</script>

<template>
  <h1>{{ serverGreeting }}</h1>
  <p>{{ clientGreeting }}</p>
</template>
