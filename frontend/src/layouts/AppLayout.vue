<template>
  <div class="app-layout">
    <!-- Sidebar -->
    <aside class="sidebar">
      <div class="sidebar-logo">
        📄 Cuentas de Cobro
      </div>

      <nav class="sidebar-nav">
        <div class="nav-section">Principal</div>
        <RouterLink to="/dashboard" class="nav-link">📊 Dashboard</RouterLink>
        <RouterLink to="/accounts" class="nav-link">📋 Cuentas de cobro</RouterLink>
        <RouterLink to="/account-types" class="nav-link">🏷️ Tipos de cuenta</RouterLink>
        <RouterLink to="/terceros" class="nav-link">👤 Terceros</RouterLink>

        <div class="nav-section">Reportes</div>
        <RouterLink to="/reports" class="nav-link">📈 Reportes</RouterLink>
        <RouterLink to="/reports/audit" class="nav-link" v-if="can('view_audit')">
          🔍 Auditoría
        </RouterLink>

        <template v-if="can('manage_users')">
          <div class="nav-section">Administración</div>
          <RouterLink to="/users" class="nav-link">👤 Usuarios</RouterLink>
          <RouterLink to="/roles" class="nav-link">🔐 Roles</RouterLink>
          <RouterLink to="/templates" class="nav-link" v-if="can('manage_templates')">
            📝 Plantillas
          </RouterLink>
          <RouterLink to="/payment-methods" class="nav-link" v-if="can('manage_payment_methods')">
            💳 Formas de pago
          </RouterLink>
          <RouterLink to="/consecutives" class="nav-link" v-if="can('configure_consecutives')">
            🔢 Consecutivos
          </RouterLink>
        </template>
      </nav>

      <div style="padding: 1rem; border-top: 1px solid rgba(255,255,255,.1); font-size: .8rem; color: #64748b;">
        <div style="color:#cbd5e1; font-weight:500;">{{ auth.user?.full_name }}</div>
        <div>{{ auth.user?.email }}</div>
        <button @click="logout" class="btn btn-sm" style="margin-top:.5rem; width:100%; background:rgba(255,255,255,.08); color:#cbd5e1; border-color:rgba(255,255,255,.1);">
          Cerrar sesión
        </button>
      </div>
    </aside>

    <!-- Contenido -->
    <div class="main-area">
      <header class="topbar">
        <h2 style="font-size:1rem; font-weight:600;">{{ pageTitle }}</h2>
        <div style="display:flex; align-items:center; gap:.75rem;">
          <span class="badge" style="background:#ede9fe; color:#4f46e5;">
            {{ auth.user?.roles.join(', ') }}
          </span>
        </div>
      </header>

      <main class="page-content">
        <RouterView />
      </main>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter, RouterLink, RouterView } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import { usePermissionsStore } from '@/stores/permissions'

const auth  = useAuthStore()
const perms = usePermissionsStore()
const route = useRoute()
const router = useRouter()

const can = (p: string) => perms.can(p)

const pageTitle = computed(() => {
  const map: Record<string, string> = {
    '/dashboard':        'Dashboard',
    '/accounts':         'Cuentas de cobro',
    '/accounts/new':     'Nueva cuenta de cobro',
    '/account-types':    'Tipos de cuenta de cobro',
    '/terceros':          'Terceros (proveedores / acreedores)',
    '/terceros/new':     'Registrar tercero',
    '/users':            'Usuarios',
    '/roles':            'Roles y permisos',
    '/templates':        'Plantillas legales',
    '/payment-methods':  'Formas de pago',
    '/consecutives':     'Consecutivos',
    '/reports':          'Reportes',
    '/reports/audit':    'Auditoría',
  }
  return map[route.path] || 'Cuentas de Cobro'
})

function logout() {
  auth.logout()
  router.push('/login')
}
</script>
