import api from './client'

// ── Auth ──────────────────────────────────────────────────────
export const authApi = {
  login:          (data: { username: string; password: string }) =>
                    api.post('/auth/login', data),
  loginGoogle:    (data: { username: string; id_token: string }) =>
                    api.post('/auth/google', data),
  capabilities:   () => api.get('/auth/capabilities'),
  checkUsername:  (username: string) =>
                    api.get('/auth/check-username', { params: { username } }),
}

// ── Empresa ───────────────────────────────────────────────────
export const companyApi = {
  create:       (data: any) => api.post('/companies', data),
  me:           ()          => api.get('/companies/me'),
  // Registro por pasos
  registerStep1: (data: any) => api.post('/register/step1', data),
  registerVerify:(data: any) => api.post('/register/verify', data),
  registerStep3: (data: any) => api.post('/register/step3', data),
}

// ── Usuarios ──────────────────────────────────────────────────
export const usersApi = {
  list:   ()                       => api.get('/users'),
  me:     ()                       => api.get('/users/me'),
  update: (id: string, data: any)  => api.put(`/users/${id}`, data),
}

// ── Roles ─────────────────────────────────────────────────────
export const rolesApi = {
  list:         ()                       => api.get('/roles'),
  create:       (data: any)              => api.post('/roles', data),
  delete:       (id: string)             => api.delete(`/roles/${id}`),
  permissions:  (id: string)             => api.get(`/roles/${id}/permissions`),
  assignToUser: (data: any)              => api.post('/roles/assign', data),
}

// ── Invitaciones ──────────────────────────────────────────────
export const invitationsApi = {
  create: (data: { email: string; role_id?: string }) =>
            api.post('/invitations', data),
  accept: (data: { token: string; full_name: string; password: string }) =>
            api.post('/invitations/accept', data),
}

// ── Terceros (proveedores/acreedores que emiten cuentas de cobro) ──
export const tercerosApi = {
  list:   ()                      => api.get('/terceros'),
  get:    (id: string)            => api.get(`/terceros/${id}`),
  create: (data: any)             => api.post('/terceros', data),
  update: (id: string, data: any) => api.put(`/terceros/${id}`, data),
}

// Alias para compatibilidad interna
// Alias eliminado: usar tercerosApi directamente

// ── Tipos de cuenta de cobro ──────────────────────────────────
export const accountTypesApi = {
  list:    ()                      => api.get('/account-types'),
  listAll: ()                      => api.get('/account-types/all'),
  create:  (data: any)             => api.post('/account-types', data),
  update:  (id: string, data: any) => api.put(`/account-types/${id}`, data),
  delete:  (id: string)            => api.delete(`/account-types/${id}`),
}

// ── Consecutivos ──────────────────────────────────────────────
export const consecutivesApi = {
  list:   ()          => api.get('/consecutives'),
  upsert: (data: any) => api.post('/consecutives', data),
}

// ── Formas de pago ────────────────────────────────────────────
export const paymentMethodsApi = {
  list:           ()          => api.get('/payment-methods'),
  create:         (data: any) => api.post('/payment-methods', data),
  delete:         (id: string)=> api.delete(`/payment-methods/${id}`),
  assignToUser:   (data: any) => api.post('/payment-methods/assign', data),
  myMethods:      ()          => api.get('/payment-methods/me'),
}

// ── Plantillas ────────────────────────────────────────────────
export const templatesApi = {
  list:      ()                      => api.get('/templates'),
  create:    (data: any)             => api.post('/templates', data),
  update:    (id: string, data: any) => api.put(`/templates/${id}`, data),
  delete:    (id: string)            => api.delete(`/templates/${id}`),
  variables: ()                      => api.get('/templates/variables'),
}

// ── Cuentas de cobro ──────────────────────────────────────────
export const accountsApi = {
  list:         (params?: any)                => api.get('/accounts', { params }),
  get:          (id: string)                  => api.get(`/accounts/${id}`),
  create:       (data: any)                   => api.post('/accounts', data),
  update:       (id: string, data: any)       => api.put(`/accounts/${id}`, data),
  delete:       (id: string)                  => api.delete(`/accounts/${id}`),
  changeStatus: (id: string, data: any)       => api.patch(`/accounts/${id}/status`, data),
  download:     (id: string, format: string)  =>
                  api.get(`/accounts/${id}/download`, {
                    params: { format },
                    responseType: format === 'pdf' ? 'blob' : 'text',
                  }),
  exportCsv:    () =>
                  api.get('/accounts/export/csv', { responseType: 'blob' }),
}

// ── Reportes ──────────────────────────────────────────────────
export const reportsApi = {
  dashboard: ()        => api.get('/reports/dashboard'),
  byUser:    ()        => api.get('/reports/by-user'),
  audit:     (params?: any) => api.get('/reports/audit', { params }),
}
