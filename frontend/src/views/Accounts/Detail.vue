<template>
  <div style="max-width:700px;">
    <div style="display:flex;align-items:center;gap:1rem;margin-bottom:1.5rem;flex-wrap:wrap;">
      <RouterLink to="/accounts" class="btn btn-outline btn-sm">← Volver</RouterLink>
      <h1>{{ account?.consecutive }}</h1>
      <span v-if="account" :class="'badge badge-'+account.status">{{ account.status }}</span>
      <span v-if="account?.payment_type==='credito' && account?.status==='pendiente'"
            :style="`font-size:.8rem;padding:.2rem .6rem;border-radius:12px;font-weight:600;
                     background:${dueColor(account.due_date)}18;color:${dueColor(account.due_date)};`">
        {{ dueLabel(account.due_date) }}
      </span>
    </div>

    <div v-if="loading" style="text-align:center;padding:3rem;color:var(--text-muted);">Cargando...</div>

    <div v-else-if="account">

      <!-- Acciones -->
      <div style="display:flex;gap:.75rem;margin-bottom:1.25rem;flex-wrap:wrap;">
        <button @click="downloadDoc('pdf')" class="btn btn-outline">📄 PDF</button>
        <button @click="downloadDoc('xml')" class="btn btn-outline">📋 XML</button>
        <button v-if="account.status==='pendiente' && account.payment_type==='credito'"
                @click="showPagoModal=true" class="btn btn-primary"
                style="background:var(--success);border-color:var(--success);">
          💳 Registrar pago
        </button>
        <RouterLink v-if="account.status==='pendiente'"
                    :to="`/accounts/${account.id}/edit`" class="btn btn-outline">
          ✏️ Editar
        </RouterLink>
        <button v-if="account.status!=='anulada'"
                @click="showAnularModal=true" class="btn btn-outline"
                style="color:#b45309;border-color:#b45309;">
          🚫 Anular
        </button>
        <button v-if="account.status==='pendiente'"
                @click="deleteAccount" class="btn btn-outline"
                style="color:var(--danger);border-color:var(--danger);">
          🗑️ Eliminar
        </button>
      </div>

      <!-- Modal: pago de crédito -->
      <div v-if="showPagoModal"
           style="position:fixed;inset:0;background:rgba(0,0,0,.45);
                  display:flex;align-items:center;justify-content:center;z-index:999;">
        <div class="card" style="width:420px;max-width:95vw;">
          <h2 style="margin-bottom:1rem;">💳 Registrar pago</h2>
          <p style="font-size:.875rem;color:var(--text-muted);margin-bottom:1rem;">
            {{ account.consecutive }} —
            <strong style="color:var(--success);">{{ formatCOP(account.amount) }}</strong>
          </p>
          <div v-if="pagoError" class="alert alert-error" style="margin-bottom:.75rem;">{{ pagoError }}</div>
          <div class="form-group">
            <label>Forma de pago *</label>
            <select v-model="pagoForm.payment_method_id">
              <option value="">— Seleccionar —</option>
              <option v-for="m in paymentMethods" :key="m.id" :value="m.id">{{ m.name }}</option>
            </select>
          </div>
          <div class="form-group">
            <label>Fecha de pago *</label>
            <input type="date" v-model="pagoForm.paid_date" />
          </div>
          <div class="form-group">
            <label>Notas</label>
            <input v-model="pagoForm.notes" placeholder="Ref. transferencia, cheque #..." />
          </div>
          <div style="display:flex;gap:.75rem;margin-top:.5rem;">
            <button @click="registrarPago" class="btn btn-primary" :disabled="pagoLoading" style="flex:1;">
              {{ pagoLoading ? 'Procesando...' : '✅ Confirmar pago' }}
            </button>
            <button @click="showPagoModal=false;pagoError=''" class="btn btn-outline">Cancelar</button>
          </div>
        </div>
      </div>

      <!-- Modal: anular -->
      <div v-if="showAnularModal"
           style="position:fixed;inset:0;background:rgba(0,0,0,.45);
                  display:flex;align-items:center;justify-content:center;z-index:999;">
        <div class="card" style="width:380px;max-width:95vw;">
          <h2 style="margin-bottom:.75rem;">🚫 Anular cuenta de cobro</h2>
          <p style="font-size:.875rem;color:var(--text-muted);margin-bottom:1rem;">
            <strong>{{ account.consecutive }}</strong> — El documento quedará anulado
            y permanecerá en el sistema para auditoría.
          </p>
          <div class="form-group">
            <label>Motivo de anulación *</label>
            <textarea v-model="anularNotes" rows="2"
                      placeholder="Ej: Error en el valor, duplicada, solicitud del tercero..."></textarea>
          </div>
          <div style="display:flex;gap:.75rem;margin-top:.5rem;">
            <button @click="anularAccount" class="btn btn-primary" :disabled="anularLoading"
                    style="flex:1;background:#b45309;border-color:#b45309;">
              {{ anularLoading ? 'Anulando...' : '🚫 Confirmar anulación' }}
            </button>
            <button @click="showAnularModal=false" class="btn btn-outline">Cancelar</button>
          </div>
        </div>
      </div>

      <!-- Documento visual -->
      <div class="card" style="font-family:Georgia,serif;line-height:1.8;">

        <!-- Aviso anulada -->
        <div v-if="account.status==='anulada'"
             style="margin-bottom:1rem;padding:.75rem 1rem;background:#fef2f2;
                    border:2px solid #dc2626;border-radius:var(--radius);text-align:center;">
          <strong style="color:#dc2626;font-size:1.1rem;">⛔ DOCUMENTO ANULADO</strong>
          <div v-if="account.notes" style="font-size:.85rem;color:#7f1d1d;margin-top:.25rem;">
            Motivo: {{ account.notes }}
          </div>
        </div>

        <!-- Info crédito -->
        <div v-if="account.payment_type==='credito'"
             :style="`margin-bottom:1rem;padding:.6rem .8rem;border-radius:var(--radius);
                      background:${account.status==='pagada'?'#f0fdf4':dueColor(account.due_date)+'10'};
                      border:1px solid ${account.status==='pagada'?'#bbf7d0':dueColor(account.due_date)+'40'};
                      font-size:.85rem;`">
          <strong>Pago a crédito</strong>
          <span v-if="account.due_date"> · Vence: <strong>{{ formatDateEs(account.due_date) }}</strong></span>
          <span v-if="account.paid_date"> · Pagado: <strong>{{ formatDateEs(account.paid_date) }}</strong></span>
          <span v-if="paymentMethodName"> · {{ paymentMethodName }}</span>
        </div>

        <!-- Empresa -->
        <div style="border-bottom:2px solid #1a1a1a;padding-bottom:1rem;margin-bottom:1rem;">
          <div style="font-size:1.1rem;font-weight:700;">{{ company?.name }}</div>
          <div style="font-size:.875rem;color:var(--text-muted);">NIT: {{ company?.nit }}</div>
          <div v-if="company?.address" style="font-size:.875rem;color:var(--text-muted);">{{ company.address }}</div>
          <div v-if="company?.phone" style="font-size:.875rem;color:var(--text-muted);">Tel: {{ company.phone }}</div>
        </div>

        <!-- Número y fecha -->
        <div style="display:flex;justify-content:space-between;margin-bottom:1.25rem;">
          <div>
            <div style="font-size:.8rem;color:var(--text-muted);text-transform:uppercase;">Cuenta de cobro</div>
            <div style="font-size:1.3rem;font-weight:700;">No. {{ account.consecutive }}</div>
          </div>
          <div style="text-align:right;">
            <div style="font-size:.8rem;color:var(--text-muted);">Fecha</div>
            <div style="font-weight:600;">{{ formatDateEs(account.issue_date) }}</div>
          </div>
        </div>

        <!-- Debe a -->
        <div style="background:#f8f9fb;border-radius:var(--radius);padding:.75rem 1rem;margin-bottom:1.25rem;">
          <div style="font-size:.8rem;color:var(--text-muted);text-transform:uppercase;margin-bottom:.3rem;">Debe a:</div>
          <div style="font-size:1rem;font-weight:700;">{{ tercero?.full_name }}</div>
          <div style="font-size:.875rem;">{{ tercero?.id_type }} {{ tercero?.id_number }}
            <span v-if="tercero?.phone"> · Cel: {{ tercero.phone }}</span>
          </div>
          <div v-if="tercero?.address" style="font-size:.875rem;color:var(--text-muted);">{{ tercero.address }}</div>
        </div>

        <!-- La suma de -->
        <div style="margin-bottom:1.25rem;">
          <div style="font-size:.8rem;color:var(--text-muted);text-transform:uppercase;">La suma de:</div>
          <div style="font-size:1.15rem;font-weight:700;">{{ formatCOP(account.amount) }}</div>
          <div style="font-size:.85rem;color:var(--text-muted);font-style:italic;">{{ account.amount_words }}</div>
        </div>

        <!-- Concepto -->
        <div style="margin-bottom:1.25rem;">
          <div style="font-size:.8rem;color:var(--text-muted);text-transform:uppercase;margin-bottom:.3rem;">Por concepto de:</div>
          <div style="font-size:.9rem;">{{ account.concept }}</div>
        </div>

        <!-- Retención -->
        <div v-if="account.subtotal && parseFloat(account.subtotal)!==parseFloat(account.amount)"
             style="border:1px solid var(--border);border-radius:var(--radius);
                    padding:.75rem 1rem;margin-bottom:1rem;font-size:.875rem;">
          <div style="display:flex;justify-content:space-between;margin-bottom:.25rem;">
            <span>Sub total:</span><span>{{ formatCOP(parseFloat(account.subtotal)) }}</span>
          </div>
          <div style="display:flex;justify-content:space-between;margin-bottom:.25rem;color:var(--danger);">
            <span>Retención ({{ account.retencion_pct }}%):</span>
            <span>- {{ formatCOP(parseFloat(account.retencion_valor)) }}</span>
          </div>
          <div style="display:flex;justify-content:space-between;font-weight:700;
                      border-top:1px solid var(--border);padding-top:.25rem;">
            <span>TOTAL:</span><span>{{ formatCOP(parseFloat(account.amount)) }}</span>
          </div>
        </div>

        <!-- Forma de pago -->
        <div style="border-top:1px solid var(--border);padding-top:1rem;margin-bottom:1rem;
                    display:grid;grid-template-columns:1fr 1fr;gap:1rem;">
          <div>
            <div style="font-size:.75rem;color:var(--text-muted);text-transform:uppercase;">Tipo</div>
            <div style="font-weight:600;text-transform:capitalize;">{{ account.doc_type }}</div>
          </div>
          <div>
            <div style="font-size:.75rem;color:var(--text-muted);text-transform:uppercase;">Forma de pago</div>
            <div style="font-weight:600;">{{ paymentMethodName || 'No especificada' }}</div>
          </div>
        </div>

        <!-- Notas (si no está anulada) -->
        <div v-if="account.notes && account.status!=='anulada'"
             style="background:#fffbeb;border:1px solid #fcd34d;border-radius:var(--radius);
                    padding:.6rem .8rem;margin-bottom:1rem;font-size:.8rem;color:#92400e;">
          <strong>Nota:</strong> {{ account.notes }}
        </div>

        <!-- Firma tercero -->
        <div style="border-top:2px solid #1a1a1a;padding-top:1.25rem;">
          <div style="color:var(--text-muted);margin-bottom:.75rem;font-size:.875rem;">Atentamente,</div>
          <div style="border-top:1px solid #374151;width:180px;margin-bottom:.4rem;"></div>
          <div style="font-weight:700;">{{ tercero?.full_name }}</div>
          <div style="font-size:.8rem;color:var(--text-muted);">{{ tercero?.id_type }} {{ tercero?.id_number }}</div>
          <div v-if="tercero?.phone" style="font-size:.8rem;color:var(--text-muted);">Celular: {{ tercero.phone }}</div>
          <div v-if="tercero?.address" style="font-size:.8rem;color:var(--text-muted);">{{ tercero.address }}</div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute, useRouter, RouterLink } from 'vue-router'
import { accountsApi, tercerosApi, companyApi, paymentMethodsApi } from '@/api'

const route   = useRoute()
const router  = useRouter()
const id      = route.params.id as string

const account           = ref<any>(null)
const tercero           = ref<any>(null)
const company           = ref<any>(null)
const paymentMethods    = ref<any[]>([])
const paymentMethodName = ref('')
const loading           = ref(true)

const showPagoModal  = ref(false)
const pagoLoading    = ref(false)
const pagoError      = ref('')
const pagoForm       = ref({ payment_method_id:'', paid_date:new Date().toISOString().slice(0,10), notes:'' })

const showAnularModal = ref(false)
const anularLoading   = ref(false)
const anularNotes     = ref('')

onMounted(async () => {
  try {
    const [accRes, coRes, pmRes] = await Promise.all([
      accountsApi.get(id), companyApi.me(), paymentMethodsApi.list()
    ])
    const data = accRes.data
    account.value = data.account ?? data
    company.value = coRes.data
    paymentMethods.value = pmRes.data
    if (account.value.tercero_id) {
      const tRes = await tercerosApi.get(account.value.tercero_id)
      tercero.value = tRes.data
    }
    if (account.value.payment_method_id) {
      const pm = pmRes.data.find((m: any) => m.id===account.value.payment_method_id)
      paymentMethodName.value = pm?.name || ''
    }
  } finally { loading.value=false }
})

function formatCOP(v: any) {
  return new Intl.NumberFormat('es-CO',{style:'currency',currency:'COP',maximumFractionDigits:0})
    .format(typeof v==='string'?parseFloat(v):(v??0))
}
function formatDateEs(d: string) {
  if (!d) return ''
  const [y,m,day] = d.split('T')[0].split('-')
  const meses = ['enero','febrero','marzo','abril','mayo','junio',
                 'julio','agosto','septiembre','octubre','noviembre','diciembre']
  return `${parseInt(day)} de ${meses[parseInt(m)-1]} de ${y}`
}
function dueColor(due: string) {
  if (!due) return '#6b7280'
  const diff = Math.ceil((new Date(due+'T00:00:00').getTime()-Date.now())/86400000)
  return diff<0?'#dc2626':diff<=5?'#d97706':'#059669'
}
function dueLabel(due: string) {
  if (!due) return ''
  const diff = Math.ceil((new Date(due+'T00:00:00').getTime()-Date.now())/86400000)
  if (diff<0)   return `Venció hace ${Math.abs(diff)} día${Math.abs(diff)!==1?'s':''}`
  if (diff===0) return '⚠ Vence hoy'
  if (diff===1) return '⚠ Vence mañana'
  return `Vence en ${diff} días`
}

async function registrarPago() {
  pagoError.value=''
  if (!pagoForm.value.payment_method_id){pagoError.value='Selecciona la forma de pago';return}
  pagoLoading.value=true
  try {
    await accountsApi.changeStatus(id,{
      status:'pagada', payment_method_id:pagoForm.value.payment_method_id,
      paid_date:pagoForm.value.paid_date, notes:pagoForm.value.notes||undefined,
    })
    showPagoModal.value=false
    const {data} = await accountsApi.get(id)
    account.value = data.account??data
    const pm = paymentMethods.value.find((m:any)=>m.id===pagoForm.value.payment_method_id)
    paymentMethodName.value = pm?.name||''
  } catch(e:any){pagoError.value=e.response?.data?.error||'Error al registrar el pago'}
  finally{pagoLoading.value=false}
}

async function anularAccount() {
  if (!anularNotes.value.trim()){alert('Ingresa el motivo de anulación');return}
  anularLoading.value=true
  try {
    await accountsApi.changeStatus(id,{status:'anulada',notes:anularNotes.value})
    showAnularModal.value=false
    const {data} = await accountsApi.get(id)
    account.value = data.account??data
  } catch(e:any){alert(e.response?.data?.error||'Error al anular')}
  finally{anularLoading.value=false}
}

async function deleteAccount() {
  if (!confirm('¿Eliminar permanentemente? No se puede deshacer.')) return
  await accountsApi.delete(id)
  router.push('/accounts')
}
async function downloadDoc(format: string) {
  const {data} = await accountsApi.download(id,format)
  const blob = new Blob([data],{type:format==='pdf'?'application/pdf':'application/xml'})
  const url  = URL.createObjectURL(blob)
  const a    = document.createElement('a')
  a.href=url; a.download=`${account.value?.consecutive}.${format}`; a.click()
  URL.revokeObjectURL(url)
}
</script>
