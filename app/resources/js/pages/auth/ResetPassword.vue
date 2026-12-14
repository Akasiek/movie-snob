<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import PageHeading from '@/components/PageHeading.vue';
import FormField from '@/components/FormField.vue';
import { Button } from '@/components/ui/button';

defineProps<{
  token: string;
  email: string;
}>();
</script>

<template>
  <PageHeading title="Set a new password" />

  <Form
    action="/reset-password"
    method="post"
    :reset-on-error="['password', 'password_confirmation']"
    class="grid gap-6"
    #default="{ errors, processing }"
  >
    <input type="hidden" name="token" :value="token" />
    <FormField
      name="email"
      label="Email"
      type="email"
      autocomplete="username"
      :default-value="email"
      readonly
      :error="errors.email"
    />
    <FormField
      name="password"
      label="New password"
      type="password"
      autocomplete="new-password"
      :error="errors.password"
    />
    <FormField
      name="password_confirmation"
      label="Confirm new password"
      type="password"
      autocomplete="new-password"
      :error="errors.password_confirmation"
    />

    <Button type="submit" :disabled="processing">Reset password</Button>
  </Form>
</template>
