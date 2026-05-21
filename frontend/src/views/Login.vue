<template>
  <div style="min-height:100vh; display:flex; align-items:center; justify-content:center;
              background:var(--bg); padding:1rem;">
    <div class="card" style="width:100%; max-width:380px;">

      <div style="text-align:center; margin-bottom:1.75rem;">
        <div style="font-size:2.5rem;">📄</div>
        <h1 style="margin-top:.5rem; font-size:1.4rem;">Cuentas de Cobro</h1>
        <p style="color:var(--text-muted); font-size:.875rem;">Colombia</p>
      </div>

      <div v-if="error" class="alert alert-error" style="margin-bottom:1rem;">
        {{ error }}
      </div>

      <form @submit.prevent="doLogin">
        <div class="form-group">
          <label>Usuario</label>
          <input v-model="username" type="text" required autofocus
                 autocomplete="username"
                 placeholder="tu.usuario"
                 style="font-size:1rem;" />
        </div>

        <div class="form-group">
          <label>Contraseña</label>
          <div style="position:relative;">
            <input v-model="password"
                   :type="showPwd ? 'text' : 'password'"
                   required autocomplete="current-password"
                   placeholder="••••••••"
                   style="font-size:1rem; padding-right:2.5rem;" />
            <button type="button" @click="showPwd = !showPwd"
                    style="position:absolute; right:.6rem; top:50%; transform:translateY(-50%);
                           background:none; border:none; cursor:pointer; color:var(--text-muted);
                           font-size:.9rem; padding:.2rem;">
              {{ showPwd ? '🙈' : '👁️' }}
            </button>
          </div>
        </div>

        <button type="submit" class="btn btn-primary"
                style="width:100%; margin-top:.25rem;" :disabled="loading">
          {{ loading ? 'Ingresando...' : 'Iniciar sesión' }}
        </button>
      </form>

      <div v-if="googleEnabled" style="margin-top:1rem;">
        <div style="display:flex; align-items:center; gap:.5rem; margin-bottom:.75rem;">
          <div style="flex:1; height:1px; background:var(--border);"></div>
          <span style="font-size:.75rem; color:var(--text-muted);">o</span>
          <div style="flex:1; height:1px; background:var(--border);"></div>
        </div>
        <button @click="handleGoogle" class="btn btn-outline" style="width:100%;">
          <img src="https://www.google.com/favicon.ico" width="16"
               style="vertical-align:middle; margin-right:.4rem;" />
          Continuar con Google
        </button>
      </div>

      <p style="text-align:center; margin-top:1.5rem; font-size:.8rem; color:var(--text-muted);">
        ¿Tu empresa no está registrada?
        <RouterLink to="/register" style="color:var(--primary); font-weight:500;">
          Registrarse
        </RouterLink>
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter, RouterLink } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { usePermissionsStore } from '@/stores/permissions'
import { authApi } from '@/api'

const router       = useRouter()
const auth         = useAuthStore()
const perms        = usePermissionsStore()
const username     = ref('')
const password     = ref('')
const showPwd      = ref(false)
const error        = ref('')
const loading      = ref(false)
const googleEnabled = ref(false)

onMounted(async () => {
  try {
    const { data } = await authApi.capabilities()
    googleEnabled.value = data.google_oauth
  } catch { /* silenciar */ }
})

async function doLogin() {
  error.value   = ''
  loading.value = true
  try {
    await auth.login(username.value.trim(), password.value)
    await perms.load()
    router.push('/dashboard')
  } catch (e: any) {
    const status = e.response?.status
    if (status === 401) {
      error.value = 'Usuario o contraseña incorrectos'
    } else {
      error.value = e.response?.data?.error || 'Error al iniciar sesión'
    }
    password.value = '' // limpiar contraseña por seguridad
  } finally {
    loading.value = false
  }
}

async function handleGoogle() {
  error.value = 'Google OAuth no configurado en este servidor'
}
</script>
