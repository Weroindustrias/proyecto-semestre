# 📚 Organizador Inteligente de Tareas (Motor Funcional + Pomodoro)

**Materia:** Programación Funcional (3er Semestre)  
**Carrera:** Ingeniería en Computación Inteligente (ICI) - FIME, Universidad de Colima  
**Alumno:** Melvin Jaeen García Camacho  
**Profesor:** Mata López Walter Alexander  

---

## 🎯 Descripción del Proyecto

Este proyecto es una aplicación web e híbrida para escritorio que combina una interfaz responsiva con un **Motor de Evaluación Basado en Programación Funcional**. La aplicación ayuda al estudiante a priorizar automáticamente sus pendientes escolares mediante un algoritmo matemático inmutable e integra la metodología **Pomodoro** para incentivar el enfoque profundo y el registro analítico de tiempos.

## 🧠 Conceptos de Programación Funcional Aplicados

El proyecto fue construido bajo el paradigma declarativo, respetando las leyes de la programación funcional para garantizar código libre de efectos secundarios y testeable:

* **Funciones Puras:** El cálculo de la prioridad matemática y la asignación de puntajes se procesan en funciones puras sin alterar variables globales (Transparencia Referencial).
* **Inmutabilidad:** Las listas de tareas pendientes y completadas nunca se modifican directamente; se crean nuevas colecciones utilizando métodos no destructivos (`map`, `filter`, `spread operator`).
* **Higher-Order Functions:** Uso extensivo de `.map()`, `.filter()`, `.reduce()` / `.fold()` para evaluar las tareas, calcular estadísticas (ahorro de tiempo y eficiencia) y filtrar el historial.
* **Pattern Matching / Enumeraciones:** Estructuras restringidas (`Alta`, `Media`, `Baja`) para manejar casos sin lugar a errores de tipo.

## 🏗️ Árbol del Repositorio (Estructura Real)

```text
proyecto semestre/
│
├── README.md                      # Documentación principal del repositorio
├── package.json                   # Configuración central única y scripts de ejecución
├── package-lock.json              # Árbol de dependencias bloqueadas
├── .gitignore                     # Filtros para git (node_modules, dist, __pycache__)
├── Cargo.toml                     # Manifiesto de compilación y pruebas en Rust
│
├── src/                           # Motor funcional en Rust
│   └── main.rs                    # Lógica pura en Rust y suite de 17 tests unitarios
│
├── back/                          # Lógica compartida y versión Vanilla de la UI
│   ├── app.js                     # Orquestador del ciclo de renderizado declarativo
│   ├── desktop/                   # Electron: main.js (ventana) y preload.js (contextBridge)
│   ├── servidor/                  # Servidor HTTP/API REST (server.js, motor.js, tareas_db.json)
│   ├── tareas/                    # estado.js, priorizacion.js y maestros.js
│   ├── estadisticas/              # metricas.js, analisisEnfoque.js, prediccion.js, rachaMapa.js, logros.js
│   ├── pomodoro/                  # focusPomodoro.js y notificaciones.js (Web Audio)
│   └── interfaz/                  # eventos.js, renderApp.js, modalCompletar.js, flashcards.js
│
├── fron/                          # Frontend y Estilos
│   ├── index_vanilla.html         # Vista nativa de producción completa (usa fuentes Google, fallback local)
│   ├── index.html                 # Versión React (usa imports remotos de esm.sh y unpkg; requiere internet)
│   ├── style.css                  # Estilos visuales con soporte para tema Claro y Oscuro
│   ├── vite.config.js             # Configuración de Vite para React
│   └── src/                       # Componentes modulares y custom hooks de React
│       ├── App.jsx
│       ├── main.jsx
│       ├── components/            # Header, TaskForm, TaskList, TaskCard, modales
│       └── hooks/                 # useTasks, usePomodoro
│
├── Pruebas/                       # Suites de Pruebas Unitarias
│   ├── organizador_tareas.py      # Motor funcional equivalente en Python
│   ├── test_organizador.py        # 38 pruebas unitarias en Python (unittest)
│   └── priorizacion.test.js       # 10 pruebas unitarias en JavaScript (node:test)
│
└── docs/                          # Documentación Técnica y Pedagógica Complementaria
    ├── explicacion_codigo.md      # Análisis pedagógico del código
    ├── proyecto parcial.md        # Propuesta parcial original en Rust
    └── resumen_cambios_proyecto.md# Bitácora detallada de cambios
```

## 🔄 Flujo de Datos

El ciclo de vida de la información se rige por principios de inmutabilidad y funciones puras:

```mermaid
flowchart TD
    subgraph Ciclo_Tareas_Pendientes["1. Registro y Priorización de Tareas"]
        A["Formulario (TaskForm)"] -->|Datos puros de entrada| B["Estado inmutable: tareasState"]
        B -->|Colección de tareas| C["procesarYPriorizar(tareasState)"]
        C -->|Scores descendentes y razones| D["renderAppDeclarativo()"]
        D -->|Persistir en navegador| E["persistirEstado() / localStorage"]
    end

    subgraph Ciclo_Completadas_Analisis["2. Registro de Tiempos y Gamificación"]
        F["ModalCompletar (Horas reales)"] -->|construirTareaCompletada| G["tareasCompletadasState"]
        G --> H["analisisEnfoqueFuncional() (Eficiencia %)"]
        G --> I["calcularRacha() (Heatmap de productividad)"]
        G --> J["calcularPrediccionTiempo() (Estimación)"]
        G --> K["actualizarLogrosDesbloqueados() (Gamificación)"]
        H & I & J & K --> L["ModalHorasRealizadas & Badges"]
    end
```

---

## 🚀 ¿Cómo Ejecutar la Aplicación?

### 📌 Requisitos del Sistema
* **Node.js:** `v20.x` o superior (verificado con `v24.22.1`).
* **Python:** `3.10` o superior (verificado con `Python 3.14.7`).
* **Rust:** Opcional para pruebas nativas (`cargo` / `rustc`).
* **Instalación de Dependencias:** Abre la terminal en la raíz del proyecto y ejecuta:
  ```bash
  npm install
  ```

---

### 1. Servidor Web Local (Node.js)
Inicia el servidor HTTP nativo y la API REST en `back/servidor/server.js`:
```bash
npm run server
```
* **Acceso:** Abre en tu navegador 👉 **`http://localhost:3000`**
* **Conectividad:** Funciona de manera local y sirve por defecto `fron/index_vanilla.html`.

---

### 2. Aplicación de Escritorio (Electron)
Abre la aplicación en una ventana nativa de Windows con notificaciones integradas:
```powershell
# En PowerShell (limpia la variable de entorno y arranca Electron)
$env:ELECTRON_RUN_AS_NODE = $null; npm start
```
* Para compilar el ejecutable portable para Windows (.exe):
  ```bash
  npm run dist:win
  ```

---

### 3. Abrir directamente el HTML en el Navegador (Vanilla)
* Haz doble clic sobre el archivo `fron/index_vanilla.html`.
* **Conectividad:** Carga tipografías de Google Fonts si hay internet, pero **funciona sin conexión a internet** utilizando fuentes locales de respaldo del sistema sin bloquear la funcionalidad.

---

### 4. Entorno de Desarrollo Frontend con React (Vite)
La versión React está configurada con Vite y React 18:
```bash
npm run react:dev
```
* **Acceso:** Abre en tu navegador 👉 **`http://localhost:5173`**
* **Conectividad:** Requiere conexión a internet activa para resolver los paquetes de estilos remotos y tipografías.

---

## 🧪 Pruebas Unitarias y Verificación

### 1. Pruebas en Python (`unittest` - 38 pruebas)
Ejecuta la suite completa de 38 pruebas que evalúa inmutabilidad, cálculo de prioridad, transparencia referencial y funciones de alto orden:
```bash
python Pruebas/test_organizador.py -v
```

**Salida real obtenida:**
```text
test_horas_none_usa_default_2 (__main__.TestCalcularPrioridad.test_horas_none_usa_default_2)
Cuando horas_estimadas=None el sistema asume 2 horas. ... ok
test_mayor_dificultad_mayor_score (__main__.TestCalcularPrioridad.test_mayor_dificultad_mayor_score)
Con los mismos días y horas, Alta debe tener mayor score que Baja. ... ok
test_mayor_urgencia_mayor_score (__main__.TestCalcularPrioridad.test_mayor_urgencia_mayor_score)
Con la misma dificultad y horas, menos días → mayor score. ... ok
test_tarea_holgada_score_bajo (__main__.TestCalcularPrioridad.test_tarea_holgada_score_bajo)
Baja=1.0, horas=2, dias=5 → (1.0×2)/(5+0.1) ≈ 0.392 ... ok
test_tarea_urgente_score_alto (__main__.TestCalcularPrioridad.test_tarea_urgente_score_alto)
Alta=3.0, horas=4, dias=1 → (3.0×4)/(1+0.1) ≈ 10.909 ... ok
test_horas_none_cuenta_como_2 (__main__.TestCalcularTiempoTotal.test_horas_none_cuenta_como_2)
Una tarea con horas=None aporta 2 al total (valor por defecto) ... ok
test_lista_vacia_devuelve_cero (__main__.TestCalcularTiempoTotal.test_lista_vacia_devuelve_cero)
reduce con lista vacía y acumulador 0 debe devolver 0 ... ok
test_suma_correcta_de_horas (__main__.TestCalcularTiempoTotal.test_suma_correcta_de_horas)
2 + 4 + 6 + 3 = 15 horas en total ... ok
test_cero_dias_no_causa_division_por_cero (__main__.TestCasosDeBorde.test_cero_dias_no_causa_division_por_cero)
Cuando dias_restantes=0, el factor epsilon (+0.1) previene ZeroDivisionError ... ok
test_estabilidad_con_tareas_de_igual_prioridad (__main__.TestCasosDeBorde.test_estabilidad_con_tareas_de_igual_prioridad)
Tareas con igual prioridad no causan fallas ni inconsistencias en el pipeline ... ok
test_frontera_score_ligeramente_mayor_a_tres_clasifica_importante (__main__.TestCasosDeBorde.test_frontera_score_ligeramente_mayor_a_tres_clasifica_importante)
Si score = 3.01 y dias > 1, debe clasificar como IMPORTANTE ... ok
test_frontera_score_tres_exacto_clasifica_moderado (__main__.TestCasosDeBorde.test_frontera_score_tres_exacto_clasifica_moderado)
Si score == 3.0 y dias > 1, la condición estricta score > 3.0 no se cumple, clasificando como MODERADO ... ok
test_composicion_filter_y_reduce_horas_por_dificultad (__main__.TestComposicionFuncional.test_composicion_filter_y_reduce_horas_por_dificultad)
Composición declarativa: filtrar tareas Alta y reducir para obtener solo sus horas acumuladas ... ok
test_reduccion_con_un_solo_elemento (__main__.TestComposicionFuncional.test_reduccion_con_un_solo_elemento)
calcular_tiempo_total_estimado con un único elemento retorna sus horas sin fallas de base ... ok
test_filtra_correctamente_altas (__main__.TestFiltrarPorDificultad.test_filtra_correctamente_altas)
De 4 tareas, 2 son Alta → debe devolver exactamente 2 ... ok
test_filtra_correctamente_baja (__main__.TestFiltrarPorDificultad.test_filtra_correctamente_baja)
Solo 1 tarea es Baja → lista de un elemento ... ok
test_resultado_solo_contiene_la_dificultad_pedida (__main__.TestFiltrarPorDificultad.test_resultado_solo_contiene_la_dificultad_pedida)
Todos los elementos filtrados deben tener la dificultad solicitada ... ok
test_sin_coincidencias_devuelve_lista_vacia (__main__.TestFiltrarPorDificultad.test_sin_coincidencias_devuelve_lista_vacia)
Si no hay tareas de ese nivel, devuelve lista vacía (no None ni error) ... ok
test_razon_importante_score_alto (__main__.TestGenerarRazon.test_razon_importante_score_alto)
Alta=3.0, horas=5, dias=2 → score ≈ 7.14 (> 3.0 y dias > 1) ... ok
test_razon_moderado_score_bajo (__main__.TestGenerarRazon.test_razon_moderado_score_bajo)
Baja=1.0, horas=1, dias=10 → score ≈ 0.099 (≤ 3.0 y dias > 1) ... ok
test_razon_urgente_con_cero_dias (__main__.TestGenerarRazon.test_razon_urgente_con_cero_dias)
días=0 → la razón SIEMPRE debe contener 'URGENTE' ... ok
test_razon_urgente_con_un_dia (__main__.TestGenerarRazon.test_razon_urgente_con_un_dia)
días=1 también es urgente (condición ≤ 1) ... ok
test_filtrar_no_muta_la_lista_original (__main__.TestInmutabilidad.test_filtrar_no_muta_la_lista_original)
filtrar_por_dificultad debe retornar una nueva colección sin alterar la original ... ok
test_procesar_no_muta_la_lista_original (__main__.TestInmutabilidad.test_procesar_no_muta_la_lista_original)
procesar_y_priorizar no debe alterar la colección original (No efectos colaterales) ... ok
test_tarea_es_inmutable_no_permite_modificar_atributos (__main__.TestInmutabilidad.test_tarea_es_inmutable_no_permite_modificar_atributos)
Tarea(frozen=True) no debe permitir mutación de sus atributos ... ok
test_tarea_no_permite_modificar_nombre (__main__.TestInmutabilidad.test_tarea_no_permite_modificar_nombre)
Comprueba que el nombre es inmutable tras la instanciación ... ok
test_alta_mayor_que_media (__main__.TestObtenerPesoDificultad.test_alta_mayor_que_media)
El peso Alta siempre debe ser mayor que Media ... ok
test_media_mayor_que_baja (__main__.TestObtenerPesoDificultad.test_media_mayor_que_baja)
El peso Media siempre debe ser mayor que Baja ... ok
test_peso_alta_es_3 (__main__.TestObtenerPesoDificultad.test_peso_alta_es_3)
Alta debe devolver exactamente 3.0 ... ok
test_peso_baja_es_1 (__main__.TestObtenerPesoDificultad.test_peso_baja_es_1)
Baja debe devolver exactamente 1.0 ... ok
test_peso_media_es_2 (__main__.TestObtenerPesoDificultad.test_peso_media_es_2)
Media debe devolver exactamente 2.0 ... ok
test_pipeline_devuelve_todos_los_elementos (__main__.TestProcesarYPriorizar.test_pipeline_devuelve_todos_los_elementos)
El pipeline no descarta ningún elemento: len entrada = len salida ... ok
test_pipeline_lista_vacia_no_falla (__main__.TestProcesarYPriorizar.test_pipeline_lista_vacia_no_falla)
Con una lista vacía el resultado debe ser también una lista vacía ... ok
test_pipeline_orden_descendente_de_scores (__main__.TestProcesarYPriorizar.test_pipeline_orden_descendente_de_scores)
Los scores deben estar en orden DESCENDENTE (mayor a menor) ... ok
test_primer_elemento_es_el_mas_urgente (__main__.TestProcesarYPriorizar.test_primer_elemento_es_el_mas_urgente)
El Examen (Alta/1 día) debe quedar en posición 0 (mayor prioridad) ... ok
test_sustitucion_referencial_expresion_por_valor (__main__.TestTransparenciaReferencial.test_sustitucion_referencial_expresion_por_valor)
En PF, f(x) puede sustituirse directamente por su valor calculado sin alterar el programa ... ok
test_transparencia_referencial_calcular_prioridad (__main__.TestTransparenciaReferencial.test_transparencia_referencial_calcular_prioridad)
Llamar a calcular_prioridad N veces con argumentos idénticos siempre produce el mismo valor ... ok
test_transparencia_referencial_obtener_peso (__main__.TestTransparenciaReferencial.test_transparencia_referencial_obtener_peso)
obtener_peso_dificultad carece de estado interno y produce resultados deterministas ... ok

----------------------------------------------------------------------
Ran 38 tests in 0.003s

OK
```

---

### 2. Pruebas en JavaScript (`node:test` - 10 pruebas)
Ejecuta la suite de pruebas nativa en Node.js que valida las funciones puras de `back/tareas/priorizacion.js`:
```bash
npm run test:js
```

**Salida real obtenida:**
```text
> organizador-inteligente-tareas@1.0.0 test:js
> node --test "Pruebas/*.test.js"

✔ obtenerPesoDificultad - mapeo determinista por dificultad (1.8809ms)
✔ calcularPrioridad - tarea urgente con días bajos y dificultad alta (0.3197ms)
✔ calcularPrioridad - tarea holgada con días altos y dificultad baja (0.2375ms)
✔ calcularPrioridad - horas ausentes (asume 2 horas por defecto) (0.2319ms)
✔ generarRazon - clasificación URGENTE para díasRestantes <= 1 (0.5297ms)
✔ generarRazon - clasificación IMPORTANTE (score > 3.0 y días > 1) sin undefined en horas (0.4614ms)
✔ generarRazon - frontera entre IMPORTANTE y MODERADO (0.3023ms)
✔ procesarYPriorizar - ordena descendentemente por score (0.4093ms)
✔ procesarYPriorizar - maneja lista vacía sin fallar (1.8617ms)
✔ procesarYPriorizar - no muta la lista original (inmutabilidad) (0.799ms)
ℹ tests 10
ℹ suites 0
ℹ pass 10
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 200.9167
```

---

### 3. Pruebas en Rust (`cargo test` - 17 pruebas)
El archivo `src/main.rs` contiene 17 pruebas unitarias nativas con aserciones `assert_eq!` y `assert!`:
```bash
cargo test
```
*Valida pattern matching de pesos, cálculo matemático puro, clasificación agéntica, pipeline descendente, acumulación con `fold` (`calcular_tiempo_total_estimado`) y filtrado inmutable con `filter` (`filtrar_por_dificultad`).*

---

## 🤖 Uso de IA (Evidencia Académica)

* **Herramienta:** Asistentes de IA de Antigravity (Google DeepMind) con modelo [COMPLETAR POR EL ALUMNO].
* **Tareas asistidas:** Corrección del motor funcional en Rust y Python, diseño de las 38 pruebas unitarias (`unittest`) y 10 pruebas en JavaScript (`node:test`), soporte en migración a Electron/Node.js, refactorización modular del backend (`back/tareas`, `back/estadisticas`, etc.), configuración de React/Vite y actualización de documentación técnica.
* **Prompts reales del usuario (resumen):**
  1. *"quiero correr el proyecto"* (Diagnóstico y resolución de scripts de arranque).
  2. *"por q no me deja utilizar todas las funciones del proyecto ? ejemplo como los modos como oscuro o el otro..."* (Detección de CDN bloqueadas y corrección de ruta en `eventos.js`).
  3. *"quiero q cheques el acomo de los archivos en las carpetas y si estan mal acomodados acomodalos y checa donde acomodar esto package.json"* (Organización de carpetas y eliminación de duplicados).
* **Errores reales resueltos:** Errores de sintaxis en el Rust original (`pub fn nueva {`, `nombre.to._string()`), fallo `TypeError: whenReady` por variable de entorno `ELECTRON_RUN_AS_NODE=1`, error `ENOENT` por terminal fuera de raíz, typo `ponmodoro` que bloqueaba eventos UI, interpolación `"undefined hrs"` en `generarRazon` y saneamiento de `package.json` duplicados.
* **Verificación real:** Ejecución exitosa de los 38 tests en Python (`test_organizador.py`), 10 tests en JavaScript (`npm run test:js`), validación de `npm run server`, `npm run react:dev` y comprobación en Electron.
* **Decisiones y aportes propios:** Definición del problema, fórmula de priorización y pesos de dificultad (Alta=3, Media=2, Baja=1); inclusión de recordatorios/mensajes motivacionales y registro de horas reales vs estimadas; definición de arquitectura híbrida.
* **Revisión propia:** Detección de fallos en el Rust inicial, ejecución manual de pruebas unitarias, validación de la interfaz en navegador y Electron, y ajuste de rutas y textos de las tareas.

---

## 📖 Documentación Complementaria

* 📘 [Explicación del Código y Guía Pedagógica](./docs/explicacion_codigo.md): Explicación línea por línea del porqué estructural del software y sus fórmulas.
* 📝 [Bitácora y Resumen de Cambios](./docs/resumen_cambios_proyecto.md): Evolución cronológica del proyecto.
* 📋 [Propuesta de Proyecto Parcial](./docs/proyecto%20parcial.md): Documento original con especificación técnica en Rust.

---

*«Enfócate en una sola función pura a la vez: sin efectos secundarios y sin mutar tu atención.»*
