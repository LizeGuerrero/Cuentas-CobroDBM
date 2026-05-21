import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { authApi } from '@/api'

export interface AuthUser {
  user_id:    string
  company_id: string
  email:      string
  full_name:  string
  roles:      string[]
}

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem('token'))
  const user  = ref<AuthUser | null>(
    JSON.parse(localStorage.getItem('user') || 'null')
  )

  const isAuthenticated = computed(() => !!token.value && !!user.value)
  const isMaster        = computed(() => user.value?.roles.includes('Master') ?? false)

  // Login con username + password (sin company_id)
  async function login(username: string, password: string) {
    const { data } = await authApi.login({ username, password })
    _setSession(data)
  }

  async function loginGoogle(username: string, idToken: string) {
    const { data } = await authApi.loginGoogle({ username, id_token: idToken })
    _setSession(data)
  }

  function _setSession(data: any) {
    token.value = data.token
    user.value  = {
      user_id:    data.user_id,
      company_id: data.company_id,
      email:      data.email,
      full_name:  data.full_name,
      roles:      data.roles,
    }
    localStorage.setItem('token', data.token)
    localStorage.setItem('user', JSON.stringify(user.value))
  }

  function logout() {
    token.value = null
    user.value  = null
    localStorage.removeItem('token')
    localStorage.removeItem('user')
  }

  return { token, user, isAuthenticated, isMaster, login, loginGoogle, logout, setSession: _setSession }
})
