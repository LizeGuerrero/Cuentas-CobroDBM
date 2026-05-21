<template>
  <div style="min-height:100vh; display:flex; align-items:center; justify-content:center;
              background:var(--bg); padding:1.5rem;">
    <div class="card" style="width:100%; max-width:480px;">

      <!-- Logo -->
      <div style="text-align:center; margin-bottom:1.75rem;">
        <div style="font-size:2rem;">📄</div>
        <h1 style="font-size:1.3rem; margin-top:.4rem;">Cuentas de Cobro</h1>
        <p style="color:var(--text-muted); font-size:.8rem;">Colombia</p>
      </div>

      <!-- Barra de progreso -->
      <div style="margin-bottom:1.5rem;">
        <div style="display:flex; justify-content:space-between; margin-bottom:.4rem;">
          <span style="font-size:.75rem; color:var(--text-muted);">
            Paso {{ step }} de 4 —
            <span style="font-weight:600;">
              {{ ['','Datos de acceso','Verificar correo','Tipo de negocio','Datos del negocio'][step] }}
            </span>
          </span>
          <span style="font-size:.75rem; color:var(--text-muted);">{{ step * 25 }}%</span>
        </div>
        <div style="height:4px; background:var(--border); border-radius:2px; overflow:hidden;">
          <div :style="`width:${step*25}%; background:var(--primary); height:100%;
                        transition:width .3s;`"></div>
        </div>
      </div>

      <!-- Error general -->
      <div v-if="error" class="alert alert-error" style="margin-bottom:1rem;">{{ error }}</div>

      <!-- ═══ PASO 1: Datos de acceso ═══ -->
      <div v-if="step === 1">
        <p style="font-size:.85rem; color:var(--text-muted); margin-bottom:1.25rem;">
          Crea tu cuenta para acceder al sistema
        </p>
        <form @submit.prevent="goStep2">
          <div class="form-group">
            <label>Nombre de usuario *</label>
            <div style="position:relative;">
              <input v-model="s1.username" required autofocus
                     @input="checkUsername" autocomplete="username"
                     placeholder="tu.usuario"
                     :style="usernameStatus==='taken' ? 'border-color:var(--danger)' :
                             usernameStatus==='ok'    ? 'border-color:var(--success)' : ''" />
              <span style="position:absolute;right:.75rem;top:50%;transform:translateY(-50%);">
                <span v-if="usernameStatus==='ok'"    style="color:var(--success);">✓</span>
                <span v-if="usernameStatus==='taken'" style="color:var(--danger);">✗</span>
                <span v-if="usernameStatus==='check'" style="color:var(--text-muted);font-size:.8rem;">...</span>
              </span>
            </div>
            <small v-if="usernameStatus==='taken'" style="color:var(--danger);">
              Este usuario ya está en uso
            </small>
            <small v-else style="color:var(--text-muted);">
              Este será tu nombre para iniciar sesión
            </small>
          </div>
          <div class="form-group">
            <label>Correo electrónico *</label>
            <input v-model="s1.email" type="email" required
                   autocomplete="email" placeholder="tu@correo.com" />
          </div>
          <div class="form-group">
            <label>Confirmación de correo *</label>
            <input v-model="s1.emailConfirm" type="email" required
                   placeholder="Repite tu correo" />
            <small v-if="s1.email && s1.emailConfirm && s1.email !== s1.emailConfirm"
                   style="color:var(--danger);">Los correos no coinciden</small>
          </div>
          <div class="form-group">
            <label>WhatsApp</label>
            <div style="display:flex; gap:.5rem;">
              <span style="padding:.5rem .6rem; background:#f3f4f6; border:1px solid var(--border);
                            border-radius:var(--radius); font-size:.875rem; white-space:nowrap;">
                +57
              </span>
              <input v-model="s1.whatsapp" type="tel" placeholder="3xx xxx xxxx"
                     style="flex:1;" />
            </div>
            <small style="color:var(--text-muted);">Número de contacto (no un chatbot)</small>
          </div>
          <div class="form-group">
            <label>Contraseña *</label>
            <input v-model="s1.password" type="password" required
                   minlength="8" placeholder="Mínimo 8 caracteres" />
          </div>
          <div class="form-group">
            <label>Confirmar contraseña *</label>
            <input v-model="s1.passwordConfirm" type="password" required
                   placeholder="Repite la contraseña" />
            <small v-if="s1.password && s1.passwordConfirm && s1.password !== s1.passwordConfirm"
                   style="color:var(--danger);">Las contraseñas no coinciden</small>
          </div>
          <button type="submit" class="btn btn-primary" style="width:100%;" :disabled="loading">
            {{ loading ? 'Procesando...' : 'Continuar →' }}
          </button>
        </form>
        <p style="text-align:center; margin-top:1.25rem; font-size:.8rem; color:var(--text-muted);">
          ¿Ya tienes cuenta?
          <RouterLink to="/login" style="color:var(--primary);">Iniciar sesión</RouterLink>
        </p>
      </div>

      <!-- ═══ PASO 2: Verificación de correo ═══ -->
      <div v-if="step === 2">
        <div style="text-align:center; margin-bottom:1.5rem;">
          <div style="font-size:2.5rem;">📧</div>
          <p style="font-size:.9rem; margin-top:.75rem;">
            <span v-if="emailSent">
              Enviamos un código de 6 dígitos a<br>
              <strong>{{ s1.email }}</strong>
            </span>
            <span v-else style="color:var(--text-muted); font-size:.85rem;">
              (Modo desarrollo — sin SMTP configurado)<br>
              Usa el código: <strong style="color:var(--primary); font-size:1.1rem;">{{ devCode }}</strong>
            </span>
          </p>
        </div>
        <form @submit.prevent="verifyCode">
          <div class="form-group">
            <label>Código de verificación</label>
            <input v-model="verifyCodeVal" required autofocus
                   maxlength="6" placeholder="123456"
                   style="font-size:1.5rem; letter-spacing:.3em; text-align:center;" />
          </div>
          <button type="submit" class="btn btn-primary" style="width:100%;" :disabled="loading">
            {{ loading ? 'Verificando...' : 'Verificar código' }}
          </button>
        </form>
        <p style="text-align:center; margin-top:.75rem; font-size:.8rem; color:var(--text-muted);">
          <button @click="goStep2" style="background:none;border:none;cursor:pointer;
                                          color:var(--primary);font-size:.8rem;">
            Reenviar código
          </button>
        </p>
      </div>

      <!-- ═══ PASO 3: Elegir tipo ═══ -->
      <div v-if="step === 3">
        <p style="font-size:.9rem; color:var(--text-muted); margin-bottom:1.25rem;">
          ¿Cómo está constituido tu negocio?
        </p>
        <div style="display:flex; flex-direction:column; gap:.75rem;">

          <button @click="selectType('natural')"
                  style="padding:1.25rem; border:2px solid var(--border); border-radius:var(--radius);
                         background:var(--surface); cursor:pointer; text-align:left; transition:all .15s;"
                  :style="s3.company_type==='natural' ?
                    'border-color:var(--primary);background:#ede9fe;' : ''">
            <div style="font-weight:700; font-size:.95rem; margin-bottom:.2rem;">
              👤 Persona Natural
            </div>
            <div style="font-size:.8rem; color:var(--text-muted);">
              Independiente, contratista, prestador de servicios ocasionales
            </div>
          </button>

          <button @click="selectType('juridica')"
                  style="padding:1.25rem; border:2px solid var(--border); border-radius:var(--radius);
                         background:var(--surface); cursor:pointer; text-align:left; transition:all .15s;"
                  :style="s3.company_type==='juridica' ?
                    'border-color:var(--primary);background:#ede9fe;' : ''">
            <div style="font-weight:700; font-size:.95rem; margin-bottom:.2rem;">
              🏢 Persona Jurídica
            </div>
            <div style="font-size:.8rem; color:var(--text-muted);">
              Empresa, SAS, SRL, cooperativa, fundación
            </div>
          </button>
        </div>

        <button @click="step = 4" :disabled="!s3.company_type"
                class="btn btn-primary" style="width:100%; margin-top:1.25rem;">
          Continuar →
        </button>
      </div>

      <!-- ═══ PASO 4: Datos del negocio ═══ -->
      <div v-if="step === 4">
        <form @submit.prevent="finishRegister">

          <!-- Persona Natural -->
          <template v-if="s3.company_type === 'natural'">
            <p style="font-size:.85rem; color:#1e40af; background:#eff6ff; padding:.6rem .8rem;
                      border-radius:var(--radius); margin-bottom:1rem;">
              Ingresa tu nombre completo según tu documento de identidad, sin abreviaciones.
            </p>
            <div style="display:grid; grid-template-columns:1fr 1fr; gap:.75rem;">
              <div class="form-group">
                <label>Primer nombre *</label>
                <input v-model="s3.first_name" required placeholder="Juan" />
              </div>
              <div class="form-group">
                <label>Segundo nombre</label>
                <input v-model="s3.second_name" placeholder="Carlos (opcional)" />
              </div>
              <div class="form-group">
                <label>Primer apellido *</label>
                <input v-model="s3.first_surname" required placeholder="Pérez" />
              </div>
              <div class="form-group">
                <label>Segundo apellido</label>
                <input v-model="s3.second_surname" placeholder="López (opcional)" />
              </div>
            </div>
            <div class="form-group">
              <label>Tipo de documento *</label>
              <select v-model="s3.doc_type_id">
                <option value="CC">Cédula de ciudadanía (CC)</option>
                <option value="CE">Cédula de extranjería (CE)</option>
                <option value="PAS">Pasaporte</option>
              </select>
            </div>
            <div class="form-group">
              <label>Número de documento *</label>
              <input v-model="s3.cedula" required
                     placeholder="Sin puntos, guiones ni espacios" />
            </div>
            <div class="form-group">
              <label>Nombre comercial de tu negocio</label>
              <input v-model="s3.commercial_name"
                     placeholder="Nombre que usan tus clientes para referirse a ti" />
            </div>
          </template>

          <!-- Persona Jurídica -->
          <template v-else>
            <div class="form-group">
              <label>Nombre comercial *</label>
              <input v-model="s3.company_name" required
                     placeholder="Nombre por el que te conocen tus clientes" />
            </div>
            <div class="form-group">
              <label>NIT y dígito de verificación *</label>
              <input v-model="s3.nit" required
                     placeholder="9001234561 (solo números)" />
              <small style="color:var(--text-muted);">Sin puntos, guiones ni espacios</small>
            </div>
            <div class="form-group">
              <label>Razón social *</label>
              <input v-model="s3.legal_name" required
                     placeholder="Nombre tal como está en el RUT" />
            </div>
          </template>

          <!-- Campos comunes -->
          <div class="form-group">
            <label>Régimen tributario *</label>
            <select v-model="s3.regime" required>
              <option value="simplificado">Régimen Simplificado (no obligado a facturar)</option>
              <option value="comun">Régimen Común / Responsable de IVA</option>
            </select>
          </div>
          <div style="display:grid; grid-template-columns:1fr 1fr; gap:.75rem;">
            <div class="form-group">
              <label>Ciudad *</label>
              <input v-model="s3.city" required placeholder="Bogotá" />
            </div>
            <div class="form-group">
              <label>Teléfono</label>
              <input v-model="s3.phone" type="tel" placeholder="601 234 5678" />
            </div>
          </div>
          <div class="form-group">
            <label>Dirección</label>
            <input v-model="s3.address" placeholder="Calle 10 # 20-30" />
          </div>

          <div style="display:flex; gap:.75rem; margin-top:.5rem;">
            <button type="button" @click="step = 3" class="btn btn-outline">← Atrás</button>
            <button type="submit" class="btn btn-primary" style="flex:1;" :disabled="loading">
              {{ loading ? 'Creando cuenta...' : '🚀 Crear cuenta' }}
            </button>
          </div>
        </form>
      </div>

      <!-- ═══ ÉXITO ═══ -->
      <div v-if="step === 5" style="text-align:center;">
        <div style="font-size:3rem;">🎉</div>
        <h2 style="margin:.75rem 0 .5rem;">¡Bienvenido!</h2>
        <p style="color:var(--text-muted); font-size:.9rem; margin-bottom:1.5rem;">
          Tu cuenta fue creada exitosamente.<br>
          Ya puedes iniciar sesión con el usuario
          <strong style="color:var(--primary);">{{ createdUsername }}</strong>
        </p>
        <RouterLink to="/login" class="btn btn-primary" style="display:inline-block;">
          Iniciar sesión →
        </RouterLink>
      </div>

    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { RouterLink } from 'vue-router'
import { companyApi, authApi } from '@/api'

const step   = ref(1)
const error  = ref('')
const loading = ref(false)
const emailSent     = ref(false)
const devCode       = ref('')
const verifyCodeVal = ref('')
const createdUsername = ref('')
const usernameStatus  = ref<'idle'|'check'|'ok'|'taken'>('idle')
let usernameTimer: any = null

const s1 = ref({
  username: '', email: '', emailConfirm: '',
  whatsapp: '', password: '', passwordConfirm: '',
})

const s3 = ref({
  company_type:   '',
  // Natural
  first_name: '', second_name: '', first_surname: '', second_surname: '',
  doc_type_id: 'CC', cedula: '', commercial_name: '',
  // Jurídica
  company_name: '', nit: '', legal_name: '',
  // Comunes
  regime: 'simplificado', city: '', phone: '', address: '',
})

async function checkUsername() {
  const u = s1.value.username.trim()
  if (u.length < 3) { usernameStatus.value = 'idle'; return }
  clearTimeout(usernameTimer)
  usernameStatus.value = 'check'
  usernameTimer = setTimeout(async () => {
    try {
      const { data } = await authApi.checkUsername(u)
      usernameStatus.value = data.available ? 'ok' : 'taken'
    } catch { usernameStatus.value = 'idle' }
  }, 400)
}

async function goStep2() {
  error.value = ''
  if (s1.value.email !== s1.value.emailConfirm) {
    error.value = 'Los correos no coinciden'; return
  }
  if (s1.value.password !== s1.value.passwordConfirm) {
    error.value = 'Las contraseñas no coinciden'; return
  }
  if (usernameStatus.value === 'taken') {
    error.value = 'El nombre de usuario ya está en uso'; return
  }
  loading.value = true
  try {
    const { data } = await companyApi.registerStep1({
      username:  s1.value.username.trim().toLowerCase(),
      email:     s1.value.email.trim().toLowerCase(),
      password:  s1.value.password,
      whatsapp:  s1.value.whatsapp ? '+57' + s1.value.whatsapp.replace(/\D/g, '') : undefined,
    })
    emailSent.value = data.email_sent
    devCode.value   = data.code_hint || ''
    step.value = 2
  } catch (e: any) {
    error.value = e.response?.data?.error || 'Error al crear la cuenta'
  } finally {
    loading.value = false
  }
}

async function verifyCode() {
  error.value = ''
  loading.value = true
  try {
    await companyApi.registerVerify({
      email: s1.value.email.trim().toLowerCase(),
      code:  verifyCodeVal.value.trim(),
    })
    step.value = 3
  } catch (e: any) {
    error.value = e.response?.data?.error || 'Código incorrecto'
  } finally {
    loading.value = false
  }
}

function selectType(type: string) {
  s3.value.company_type = type
}

async function finishRegister() {
  error.value = ''
  loading.value = true
  try {
    const payload: any = {
      email:        s1.value.email.trim().toLowerCase(),
      company_type: s3.value.company_type,
      regime:       s3.value.regime,
      city:         s3.value.city,
      phone:        s3.value.phone || undefined,
      address:      s3.value.address || undefined,
    }

    if (s3.value.company_type === 'natural') {
      payload.first_name      = s3.value.first_name
      payload.second_name     = s3.value.second_name || undefined
      payload.first_surname   = s3.value.first_surname
      payload.second_surname  = s3.value.second_surname || undefined
      payload.cedula          = s3.value.cedula
      payload.commercial_name = s3.value.commercial_name || undefined
    } else {
      payload.company_name = s3.value.company_name
      payload.nit          = s3.value.nit
      payload.legal_name   = s3.value.legal_name
    }

    const { data } = await companyApi.registerStep3(payload)
    createdUsername.value = data.username || s1.value.username
    step.value = 5
  } catch (e: any) {
    error.value = e.response?.data?.error || 'Error al crear la cuenta'
  } finally {
    loading.value = false
  }
}
</script>
