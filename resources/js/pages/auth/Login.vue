<script setup lang="ts">
import { Form, Link } from '@inertiajs/vue3';
import PageHeading from '@/components/PageHeading.vue';
import AuthFooter from '@/components/AuthFooter.vue';
import FormField from '@/components/FormField.vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
</script>

<template>
  <PageHeading title="Log in" description="Welcome back, snob." />

  <Form
    action="/login"
    method="post"
    :reset-on-error="['password']"
    class="grid gap-6"
    #default="{ errors, processing }"
  >
    <FormField name="email" label="Email" type="email" autocomplete="email" :error="errors.email" />
    <FormField
      name="password"
      label="Password"
      type="password"
      autocomplete="current-password"
      :error="errors.password"
    />

    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <Checkbox id="remember" name="remember" />
        <Label for="remember">Remember me</Label>
      </div>
      <Link href="/forgot-password" class="text-sm underline-offset-4 hover:underline">Forgot password?</Link>
    </div>

    <Button type="submit" :disabled="processing">Log in</Button>
  </Form>

  <AuthFooter>
    <p>
      No account yet?
      <Link href="/register" class="text-foreground underline-offset-4 hover:underline">Sign up</Link>
    </p>
  </AuthFooter>
</template>
