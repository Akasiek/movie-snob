<script setup lang="ts">
import { Form, usePage } from '@inertiajs/vue3';
import { Input } from '@/components/ui/input';

const page = usePage();
const query = new URL(page.url, 'http://localhost').searchParams.get('q') ?? '';
</script>

<template>
  <Form action="/movies" method="get">
    <Input
      name="q"
      type="search"
      placeholder="Search movies"
      aria-label="Search movies"
      maxlength="100"
      :default-value="query"
    />
  </Form>
</template>
