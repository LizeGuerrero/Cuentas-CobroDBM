import { createRouter, createWebHistory, RouteRecordRaw } from 'vue-router'
import { useAuthStore } from '@/stores/auth'

const routes: RouteRecordRaw[] = [
  // Públicas
  { path: '/login',              component: () => import('@/views/Login.vue') },
  { path: '/register',           component: () => import('@/views/Register.vue') },
  { path: '/accept-invitation',  component: () => import('@/views/AcceptInvitation.vue') },

  // Protegidas
  {
    path: '/',
    component: () => import('@/layouts/AppLayout.vue'),
    meta: { requiresAuth: true },
    children: [
      { path: '',          redirect: '/dashboard' },
      { path: 'dashboard', component: () => import('@/views/Dashboard.vue') },

      // Cuentas de cobro
      { path: 'accounts',          component: () => import('@/views/Accounts/List.vue') },
      { path: 'accounts/new',      component: () => import('@/views/Accounts/Create.vue') },
      { path: 'accounts/:id',      component: () => import('@/views/Accounts/Detail.vue') },
      { path: 'accounts/:id/edit', component: () => import('@/views/Accounts/Edit.vue') },

      // Clientes
      { path: 'terceros',    component: () => import('@/views/Terceros/List.vue') },
      { path: 'terceros/new',component: () => import('@/views/Terceros/Form.vue') },
      { path: 'terceros/:id',component: () => import('@/views/Terceros/Form.vue') },

      // Administración (requieren permiso adicional)
      { path: 'users',             component: () => import('@/views/Admin/Users.vue'),
        meta: { permission: 'manage_users' } },
      { path: 'roles',             component: () => import('@/views/Admin/Roles.vue'),
        meta: { permission: 'manage_roles' } },
      { path: 'templates',         component: () => import('@/views/Admin/Templates.vue'),
        meta: { permission: 'manage_templates' } },
      { path: 'payment-methods',   component: () => import('@/views/Admin/PaymentMethods.vue'),
        meta: { permission: 'manage_payment_methods' } },
      { path: 'account-types',     component: () => import('@/views/Admin/AccountTypes.vue'),
        meta: { permission: 'manage_templates' } },
      { path: 'consecutives',      component: () => import('@/views/Admin/Consecutives.vue'),
        meta: { permission: 'configure_consecutives' } },

      // Reportes
      { path: 'reports',           component: () => import('@/views/Reports/Dashboard.vue'),
        meta: { permission: 'generate_reports' } },
      { path: 'reports/audit',     component: () => import('@/views/Reports/Audit.vue'),
        meta: { permission: 'view_audit' } },
    ]
  },

  { path: '/:pathMatch(.*)*', redirect: '/dashboard' }
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

// Guard global de autenticación
router.beforeEach((to) => {
  const auth = useAuthStore()

  if (to.meta.requiresAuth && !auth.isAuthenticated) {
    return '/login'
  }
  if ((to.path === '/login' || to.path === '/register') && auth.isAuthenticated) {
    return '/dashboard'
  }
})

export default router
