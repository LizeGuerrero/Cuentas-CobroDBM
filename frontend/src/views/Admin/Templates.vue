<template>
  <div>
    <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:1.25rem;">
      <div>
        <h1>Plantillas de documento</h1>
        <p style="color:var(--text-muted); font-size:.875rem; margin-top:.25rem;">
          Define cómo se ve el PDF de cada cuenta de cobro
        </p>
      </div>
      <button @click="openNew" class="btn btn-primary">+ Nueva plantilla</button>
    </div>

    <!-- Variables disponibles -->
    <div class="card" style="margin-bottom:1.25rem; background:#fffbeb; border-color:#fcd34d;">
      <div style="font-size:.8rem; font-weight:600; margin-bottom:.5rem; color:#92400e;">
        Variables disponibles para usar en el cuerpo:
      </div>
      <div style="display:flex; flex-wrap:wrap; gap:.35rem;">
        <code v-for="v in VARIABLES" :key="v.key"
              @click="insertVariable(v.key)"
              style="background:#fef3c7; padding:.2rem .4rem; border-radius:3px;
                     font-size:.78rem; cursor:pointer; border:1px solid #fcd34d;"
              :title="v.desc">
          {{ v.key }}
        </code>
      </div>
      <div style="font-size:.75rem; color:#92400e; margin-top:.4rem;">
        💡 Haz clic en una variable para insertarla en el editor
      </div>
    </div>

    <!-- Editor / Formulario -->
    <div v-if="showEditor" class="card" style="margin-bottom:1.25rem; border-color:var(--primary); border-width:2px;">
      <h2 style="margin-bottom:1.25rem;">
        {{ editingId ? '✏️ Editar plantilla' : '+ Nueva plantilla' }}
      </h2>
      <div v-if="editorError" class="alert alert-error" style="margin-bottom:1rem;">{{ editorError }}</div>

      <form @submit.prevent="saveTemplate">
        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem;">
          <div class="form-group">
            <label>Nombre de la plantilla *</label>
            <input v-model="editorForm.name" required
                   placeholder="Ej: Plantilla honorarios personas naturales" />
          </div>
          <div class="form-group">
            <label>Tipo de documento</label>
            <select v-model="editorForm.doc_type">
              <option value="honorarios">Honorarios profesionales</option>
              <option value="servicios">Prestación de servicios</option>
              <option value="bienes">Compra de bienes</option>
              <option value="arrendamientos">Arrendamiento</option>
            </select>
          </div>
        </div>

        <div style="display:grid; grid-template-columns:1fr 1fr; gap:1rem;">
          <!-- Editor del cuerpo -->
          <div class="form-group">
            <label>
              Cuerpo del documento *
              <span style="font-size:.75rem; color:var(--text-muted); font-weight:400;">
                — usa las variables de arriba
              </span>
            </label>
            <textarea
              ref="bodyTextarea"
              v-model="editorForm.body"
              rows="18"
              required
              style="font-family: 'Courier New', monospace; font-size:.82rem;
                     line-height:1.6; resize:vertical;"
              placeholder="Escribe aquí el cuerpo del documento..."
            ></textarea>
          </div>

          <!-- Preview en vivo -->
          <div>
            <label style="display:block; margin-bottom:.35rem; font-size:.875rem; font-weight:500;">
              Vista previa
            </label>
            <div style="border:1px solid var(--border); border-radius:var(--radius);
                        padding:1rem; background:#fff; font-size:.8rem;
                        line-height:1.7; white-space:pre-wrap; min-height:280px;
                        max-height:380px; overflow-y:auto; font-family: Georgia, serif;
                        color:#1a1a1a;">
              {{ previewText }}
            </div>
          </div>
        </div>

        <div class="form-group">
          <label>
            Texto legal (se inserta donde pongas {{texto_legal}})
          </label>
          <textarea v-model="editorForm.legal_text" rows="4"
                    style="font-size:.82rem; font-family:'Courier New',monospace;"
                    placeholder="De conformidad con el artículo 615 y 616-2 del Estatuto Tributario...">
          </textarea>
        </div>

        <div style="display:flex; align-items:center; gap:1.5rem; margin-bottom:1rem;">
          <label style="display:flex; align-items:center; gap:.4rem; cursor:pointer; font-weight:400;">
            <input type="checkbox" v-model="editorForm.is_default" />
            Establecer como predeterminada para este tipo
          </label>
        </div>

        <div style="display:flex; gap:.75rem;">
          <button type="submit" class="btn btn-primary" :disabled="editorSaving">
            {{ editorSaving ? 'Guardando...' : '💾 Guardar plantilla' }}
          </button>
          <button type="button" @click="cancelEditor" class="btn btn-outline">
            Cancelar
          </button>
          <button type="button" @click="resetToDefault" class="btn btn-outline btn-sm"
                  style="margin-left:auto; font-size:.8rem;">
            Restaurar texto por defecto
          </button>
        </div>
      </form>
    </div>

    <!-- Lista de plantillas existentes -->
    <div class="card">
      <h2 style="margin-bottom:1rem;">Plantillas guardadas</h2>
      <div v-if="loading" style="text-align:center; padding:2rem; color:var(--text-muted);">
        Cargando...
      </div>
      <div v-else-if="templates.length === 0"
           style="text-align:center; padding:2rem; color:var(--text-muted);">
        <p>No hay plantillas aún.</p>
        <button @click="openNew" class="btn btn-primary" style="margin-top:.75rem;">
          Crear primera plantilla
        </button>
      </div>
      <div v-else>
        <div v-for="t in templates" :key="t.id"
             style="border:1px solid var(--border); border-radius:var(--radius);
                    padding:1rem; margin-bottom:.75rem;">
          <div style="display:flex; justify-content:space-between; align-items:flex-start;">
            <div style="flex:1;">
              <div style="display:flex; align-items:center; gap:.5rem; flex-wrap:wrap;">
                <strong>{{ t.name }}</strong>
                <span v-if="t.is_default" class="badge"
                      style="background:#ede9fe; color:#4f46e5;">
                  ⭐ Predeterminada
                </span>
                <span v-if="!t.active" class="badge badge-anulada">Inactiva</span>
                <span class="badge"
                      style="background:#f3f4f6; color:#374151; text-transform:capitalize;">
                  {{ t.doc_type }}
                </span>
              </div>
              <!-- Preview del body -->
              <div style="margin-top:.6rem; padding:.6rem; background:#f8f9fb;
                          border-radius:4px; font-size:.78rem; color:var(--text-muted);
                          white-space:pre-wrap; max-height:80px; overflow:hidden;
                          font-family:monospace;">
                {{ t.body?.slice(0, 250) }}{{ (t.body?.length || 0) > 250 ? '...' : '' }}
              </div>
            </div>
            <div style="display:flex; gap:.4rem; margin-left:1rem; flex-shrink:0;">
              <button @click="edit(t)" class="btn btn-sm btn-outline">Editar</button>
              <button @click="deleteTemplate(t.id)" class="btn btn-sm"
                      style="background:var(--danger); color:#fff; border-color:var(--danger);">
                Eliminar
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { templatesApi } from '@/api'

const VARIABLES = [
  { key: '{{consecutivo}}',       desc: 'Número consecutivo (CC-000001)' },
  { key: '{{fecha}}',             desc: 'Fecha en español (15 de marzo de 2026)' },
  { key: '{{empresa}}',           desc: 'Nombre de la empresa emisora' },
  { key: '{{nit_empresa}}',       desc: 'NIT de la empresa' },
  { key: '{{direccion}}',         desc: 'Dirección de la empresa' },
  { key: '{{telefono}}',          desc: 'Teléfono de la empresa' },
  { key: '{{tercero}}',           desc: 'Nombre del proveedor/acreedor' },
  { key: '{{nit_tercero}}',       desc: 'Identificación del tercero' },
  { key: '{{concepto}}',          desc: 'Descripción del pago' },
  { key: '{{valor}}',             desc: 'Valor total en pesos (1.500.000)' },
  { key: '{{subtotal}}',          desc: 'Subtotal antes de retención' },
  { key: '{{retencion_pct}}',     desc: 'Porcentaje de retención (ej: 3.50)' },
  { key: '{{retencion_valor}}',   desc: 'Valor de la retención' },
  { key: '{{valor_letras}}',      desc: 'Valor en letras (UN MILLÓN...)' },
  { key: '{{forma_pago}}',        desc: 'Forma de pago (Efectivo, Transferencia...)' },
  { key: '{{tipo_pago}}',         desc: 'Tipo: contado o crédito' },
  { key: '{{fecha_vencimiento}}', desc: 'Fecha límite de pago (solo crédito)' },
  { key: '{{texto_legal}}',       desc: 'Texto legal configurable' },
]

const DEFAULT_BODY = `CUENTA DE COBRO No. {{consecutivo}}

Fecha: {{fecha}}

DATOS DEL EMISOR
{{empresa}}
NIT: {{nit_empresa}}
{{direccion}}
{{telefono}}

SEÑORES
{{tercero}}
Identificación: {{nit_tercero}}

El suscrito {{tercero}} se permite cobrar la siguiente suma:

CONCEPTO
{{concepto}}

VALOR: $ {{valor}}
SON: {{valor_letras}}

FORMA DE PAGO: {{forma_pago}}
TIPO DE PAGO: {{tipo_pago}}
FECHA LÍMITE DE PAGO: {{fecha_vencimiento}}

{{texto_legal}}`

const DEFAULT_LEGAL = `De conformidad con el artículo 615 y 616-2 del Estatuto Tributario y la Resolución 000042 de 2020 de la DIAN, la persona natural {{empresa}}, cuyos ingresos no superan los topes establecidos en UVT, no está obligada a expedir factura electrónica. El presente documento se emite como cuenta de cobro.`

const PREVIEW_VARS: Record<string, string> = {
  '{{consecutivo}}':       'CC-000001',
  '{{fecha}}':             '15 de marzo de 2026',
  '{{empresa}}':           'Mi Empresa SAS',
  '{{nit_empresa}}':       '900.123.456-1',
  '{{direccion}}':         'Calle 10 # 20-30, Bogotá',
  '{{telefono}}':          '601 234 5678',
  '{{tercero}}':           'Juan Carlos Pérez López',
  '{{nit_tercero}}':       'CC 12.345.678',
  '{{concepto}}':          'Prestación de servicios de consultoría contable - marzo 2026',
  '{{valor}}':             '2.500.000',
  '{{subtotal}}':          '2.578.330',
  '{{retencion_pct}}':     '3.50',
  '{{retencion_valor}}':   '78.330',
  '{{valor_letras}}':      'DOS MILLONES QUINIENTOS MIL PESOS 00/100 M/CTE',
  '{{forma_pago}}':        'Transferencia Bancolombia',
  '{{tipo_pago}}':         'Crédito',
  '{{fecha_vencimiento}}': '31 de marzo de 2026',
  '{{texto_legal}}':       'De conformidad con el artículo 615 y 616-2 del Estatuto Tributario...',
}

const templates    = ref<any[]>([])
const loading      = ref(true)
const showEditor   = ref(false)
const editingId    = ref<string | null>(null)
const editorError  = ref('')
const editorSaving = ref(false)
const bodyTextarea = ref<HTMLTextAreaElement | null>(null)

const editorForm = ref<{
  name: string; doc_type: string;
  body: string; legal_text: string;
  is_default: boolean;
}>({
  name: '', doc_type: 'honorarios',
  body: DEFAULT_BODY, legal_text: DEFAULT_LEGAL,
  is_default: false,
})

// Preview en vivo — reemplaza variables con datos de ejemplo
const previewText = computed(() => {
  let text = editorForm.value.body || ''
  // Reemplazar texto_legal primero con el campo legal_text
  text = text.replace('{{texto_legal}}', editorForm.value.legal_text || '')
  // Luego el resto de variables con datos de ejemplo
  for (const [key, val] of Object.entries(PREVIEW_VARS)) {
    if (key !== '{{texto_legal}}') text = text.split(key).join(val)
  }
  return text
})

onMounted(loadTemplates)

async function loadTemplates() {
  loading.value = true
  const { data } = await templatesApi.list()
  templates.value = data
  loading.value = false
}

function openNew() {
  editingId.value = null
  editorForm.value = {
    name: '', doc_type: 'honorarios',
    body: DEFAULT_BODY, legal_text: DEFAULT_LEGAL,
    is_default: false,
  }
  editorError.value = ''
  showEditor.value = true
  setTimeout(() => window.scrollTo({ top: 0, behavior: 'smooth' }), 50)
}

function edit(t: any) {
  editingId.value = t.id
  editorForm.value = {
    name: t.name, doc_type: t.doc_type,
    body: t.body || DEFAULT_BODY,
    legal_text: t.legal_text || DEFAULT_LEGAL,
    is_default: t.is_default,
  }
  editorError.value = ''
  showEditor.value = true
  setTimeout(() => window.scrollTo({ top: 0, behavior: 'smooth' }), 50)
}

function cancelEditor() {
  showEditor.value = false
  editingId.value = null
}

function resetToDefault() {
  editorForm.value.body = DEFAULT_BODY
  editorForm.value.legal_text = DEFAULT_LEGAL
}

function insertVariable(v: string) {
  if (!bodyTextarea.value) {
    editorForm.value.body += v
    return
  }
  const el = bodyTextarea.value
  const start = el.selectionStart ?? editorForm.value.body.length
  const end   = el.selectionEnd   ?? start
  editorForm.value.body =
    editorForm.value.body.slice(0, start) + v + editorForm.value.body.slice(end)
  setTimeout(() => {
    el.focus()
    el.setSelectionRange(start + v.length, start + v.length)
  }, 0)
}

async function saveTemplate() {
  editorError.value = ''
  editorSaving.value = true
  try {
    if (editingId.value) {
      await templatesApi.update(editingId.value, editorForm.value)
    } else {
      await templatesApi.create(editorForm.value)
    }
    showEditor.value = false
    editingId.value = null
    await loadTemplates()
  } catch (e: any) {
    editorError.value = e.response?.data?.error || 'Error al guardar la plantilla'
  } finally {
    editorSaving.value = false
  }
}

async function deleteTemplate(id: string) {
  if (!confirm('¿Eliminar esta plantilla?')) return
  await templatesApi.delete(id)
  await loadTemplates()
}
</script>
