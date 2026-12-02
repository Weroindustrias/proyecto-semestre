# 📝 Resumen de Cambios Aplicados en el Proyecto

**Alumno:** Melvin Jaeen García Camacho  
**Materia:** Programación Funcional  
**Proyecto:** Organizador Inteligente de Tareas (Motor Funcional + Pomodoro + Web & Desktop App)  
**Última Actualización (Timestamp):** `2026-11-26T23:00:00-06:00`  

---

## 🛠️ 1. Correcciones y Mejoras en el Código Rust (`src/main.rs`)

### ❌ Errores Identificados en el Código Anterior:
1. **Sintaxis Incompleta en Firma de Función:** `pub fn nueva {` faltaba paréntesis de argumentos y tipo de retorno `-> Self`.
2. **Error de Tipografía (Typo):** `nombre.to._string()` contenía un punto extra `._`.
3. **Bloque de Estructura Mal Alineado:** `Self { Tarea { ... } }` tenía doble anidamiento incorrecto.
4. **Código Incompleto:** Faltaba la implementación de las funciones puras de evaluación, el pipeline de iteradores, el `main()` ejecutable y el módulo de pruebas unitarias.

### ✅ Cambios Aplicados:
* **Firma e Implementación de Constructor Limpio:**
  ```rust
  impl Tarea {
      pub fn nueva(
          nombre: &str,
          materia: &str,
          dias_restantes: u32,
          dificultad: Dificultad,
          horas_estimadas: Option<u32>,
      ) -> Self {
          Tarea {
              nombre: nombre.to_string(),
              materia: materia.to_string(),
              dias_restantes,
              dificultad,
              horas_estimadas,
          }
      }
  }
  ```

* **Inclusión de Funciones Puras:**
  1. `obtener_peso_dificultad(&Dificultad) -> f64`: Pattern matching exhaustivo (`match`) para asignar pesos.
  2. `calcular_prioridad(&Tarea) -> f64`: Cálculo del score matemático de prioridad $\text{Score} = \frac{\text{peso} \times \text{horas}}{\text{días} + 0.1}$.
  3. `generar_razon(&Tarea, f64) -> String`: Generador agéntico de explicaciones cualitativas para el estudiante.

* **Canalización Funcional (Pipeline):**
  ```rust
  pub fn procesar_y_priorizar(tareas: &[Tarea]) -> Vec<(&Tarea, f64, String)> {
      let mut lista_evaluada: Vec<(&Tarea, f64, String)> = tareas
          .iter()
          .map(|t| {
              let score = calcular_prioridad(t);
              let razon = generar_razon(t, score);
              (t, score, razon)
          })
          .collect();

      lista_evaluada.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
      lista_evaluada
  }
  ```

* **Adición de Funciones de Alto Orden (`fold` y `filter`):**
  1. `calcular_tiempo_total_estimado(&[Tarea]) -> u32`: Acumula el tiempo total estimado usando el combinador funcional `.iter().fold(...)`.
  2. `filtrar_por_dificultad(&[Tarea], Dificultad) -> Vec<&Tarea>`: Filtra la colección inmutable según la enum deseada mediante `.iter().filter(...)`.

* **Creación de Ejecutable Equivalente en Python:**
  * Se construyó el script [`Pruebas/organizador_tareas.py`](../Pruebas/organizador_tareas.py) que réplica la exactitud del motor de Rust utilizando `dataclasses(frozen=True)`, `match/case`, `map`, `filter`, `reduce` y Type Hints.
  * **Verificación de Ejecución:** Probado y ejecutado exitosamente con **100% de aserciones aprobadas (`SUCCESS: All unit tests with assert passed successfully!`)**.

---

## 🍅 2. Sesión 28-Sep-2026: Implementación Completa de Pomodoro & Mejoras UI

### 📂 Archivos Modificados

| Archivo | Tipo de Cambio |
|---|---|
| `back/app.js` | ✅ Lógica Pomodoro, alarma Web Audio, máquina de estados, prioridad de mensajes |
| `fron/style.css` | ✅ Refactorización de formato (sin cambios visuales) |
| `fron/index.html` | ✅ Nuevos botones Pomodoro en el Focus Banner |
| `docs/explicacion_codigo.md` | ✅ Sección 6 añadida con documentación pedagógica |

### 🔧 Cambios Clave:
* **Máquina de Estados `focusSession`:** Transición limpia entre fases (`config`, `enfoque`, `descanso`).
* **Web Audio API:** Generador de tonos duales (880 Hz / 1046 Hz) sin dependencias ni archivos `.mp3` externos.
* **Separación de Tiempos:** El tiempo de descanso ya no contamina el cálculo de horas reales trabajadas (`segundosEnfoqueAcumulados`).

---

## 🧪 3. Sesión 30-Sep-2026: Cobertura de Pruebas Unitarias

* **Python (`unittest`):** 38 pruebas unitarias formales divididas en 10 grupos temáticos en [`Pruebas/test_organizador.py`](../Pruebas/test_organizador.py), validando funciones puras, inmutabilidad y cálculo de score.
* **Rust (`#[cfg(test)]`):** 17 pruebas unitarias en [`src/main.rs`](../src/main.rs) verificando pattern matching, pipelines con iteradores, `fold`, `filter` y evaluación funcional.

---

## ⚡ 4. Sesión Octubre 2026: Migración a Electron, Servidor Web Node.js y Arquitectura Híbrida

### 📂 Archivos Creados y Modificados

| Archivo | Tipo de Cambio | Descripción |
|---|---|---|
| [`package.json`](../package.json) | ✅ Creado en raíz | Configuración del proyecto, dependencias (`electron`, `electron-builder`) y scripts (`start`, `server`, `web`, `dist:win`). |
| [`back/desktop/main.js`](../back/desktop/main.js) | ✅ Creado en `back/desktop/` | Proceso principal de Electron. Ventana aislada (1280x860), seguridad con contextIsolation y handlers IPC conectados a Node. |
| [`back/desktop/preload.js`](../back/desktop/preload.js) | ✅ Creado en `back/desktop/` | Puente seguro (`contextBridge`) que expone `electronAPI` (`isElectron`, `notify`, `motor.*`). |
| [`back/servidor/motor.js`](../back/servidor/motor.js) | ✅ Creado en `back/servidor/` | Motor funcional migrado a módulo CommonJS en Node.js puro (`map`, `filter`, `reduce`, algoritmos de prioridad y racha). |
| [`back/servidor/server.js`](../back/servidor/server.js) | ✅ Creado en `back/servidor/` | Servidor HTTP nativo en Node.js con API REST (`/api/tareas`, `/api/analisis`) y servidor estático para Web App. |
| [`back/app.js`](../back/app.js) | ✅ Actualizado | Detección de entorno Electron vs Web, disparo de notificaciones de sistema operativo y tag dinámico. |
| [`fron/index.html`](../fron/index.html) | ✅ Actualizado | Limpieza de referencias, enlace al script del backend y compatibilidad completa con navegador y ventana Electron. |
| [`.gitignore`](../.gitignore) | ✅ Actualizado | Protección contra versionado de `node_modules/`, `dist/` y logs. |
| [`README.md`](../README.md) | ✅ Actualizado | Guía paso a paso para ejecutar como Web App en navegador, Desktop App con Electron o Servidor Node. |

---

## 🚀 5. Listado y Clasificación por Nivel de Prototipo

Para contextualizar el grado de madurez del proyecto según los estándares de ingeniería de software (Nivel de Madurez Tecnológica / TRL y fases de prototipado):

| Componente | Nivel de Prototipo | TRL Estimado | Estado Actual | Justificación Técnica |
|---|---|:---:|:---:|---|
| **Motor Matemático en Rust (`src/main.rs`)** | **Prototipo Funcional / Alfa** | TRL 4 | 🟢 Concluido | Modelo formal de evaluación matemática pura con 17 tests unitarios, iteradores y pattern matching. |
| **Suite de Pruebas en Python (`Pruebas/`)** | **Prototipo de Validación / Beta** | TRL 5 | 🟢 Concluido | 38 aserciones unitarias automatizadas que comprueban reproducibilidad y transparencia referencial del algoritmo. |
| **Frontend Web Interactivo (`fron/`)** | **Prototipo Avanzado (Alta Fidelidad)** | TRL 6 | 🟢 Concluido | UI responsiva con modo claro/oscuro, Pomodoro activo, Web Audio API, persistencia en `localStorage` y modales dinámicos. |
| **Backend & API REST Node.js (`back/servidor/`)** | **Prototipo Operativo (Beta)** | TRL 6 | 🟢 Concluido | Servidor HTTP nativo (`server.js`) con endpoints REST funcionales, persistencia JSON y exportación modular de funciones puras (`motor.js`). |
| **Aplicación de Escritorio Electron (`back/desktop/`)** | **Prototipo Pre-Producción (Release Candidate)** | TRL 7 | 🟢 Concluido | Ejecución de escritorio aislada con IPC seguro, notificaciones nativas de Windows/macOS y empaquetado portable listo (`electron-builder`). |

### 📊 Resumen de Madurez Global del Proyecto:
* **Estado Global:** **Prototipo Funcional de Alta Fidelidad / Pre-Producción (TRL 6 - 7)**.
* **Capacidad:** Ejecutable indistintamente en navegador web estándar, cliente servidor HTTP local o binario nativo de escritorio para Windows.

---

## 📌 6. Propuesta de Commit de Git (Avances del Proyecto)

A continuación se detalla el commit estructurado con formato estándar (*Conventional Commits*) que documenta todos los hitos y avances alcanzados:

```git
commit: feat(core): migración completa a arquitectura híbrida con Electron y backend Node.js

- Integración de Electron 45+ (`^45.0.0`):
  * Configuración de back/desktop/main.js con ventana nativa de escritorio y back/desktop/preload.js con contextBridge seguro.
  * Añadida compatibilidad con notificaciones del sistema operativo y detección de runtime.
  * Configurado empaquetador electron-builder para generar ejecutable portable de Windows.

- Migración y Refactorización del Backend a Node.js:
  * Creación de back/servidor/motor.js con funciones puras y pipeline funcional en formato CommonJS.
  * Implementación de back/servidor/server.js con servidor HTTP nativo y endpoints REST (/api/tareas, /api/analisis).
  * Soporte de persistencia en tareas_db.json manteniendo compatibilidad con localStorage en frontend.

- Frontend y Documentación:
  * Soporte dual operativo (ejecución directa en navegador, vía servidor Node o en ventana Electron).
  * Limpieza y organización de package.json en la raíz del repositorio.
  * Actualización de README.md y docs/resumen_cambios_proyecto.md con niveles de prototipo.
```


---

## 🧩 7. Sesión Noviembre 2026: Modularización por Dominios y Migración de Frontend a React

### 📂 Archivos Creados y Modificados

| Archivo / Carpeta | Tipo de Cambio | Descripción |
|---|---|---|
| `back/tareas/maestros.js` | ✅ Creado | **Tareas:** Base pedagógica inmutable de profesores y función pura `obtenerMaestro`. |
| `back/tareas/estado.js` | ✅ Creado | **Tareas:** Estado inicial de tareas y utilidades puras de persistencia en `localStorage`. |
| `back/tareas/priorizacion.js` | ✅ Creado | **Tareas:** Funciones puras de cálculo de prioridad, peso y pipeline `procesarYPriorizar`. |
| `back/estadisticas/metricas.js` | ✅ Creado | **Estadísticas:** Funciones de alto orden (`reduce`, `filter`, `map`) para conteo y materias. |
| `back/estadisticas/analisisEnfoque.js` | ✅ Creado | **Estadísticas:** Pipeline de análisis diagnóstico y cálculo de eficiencia global. |
| `back/estadisticas/prediccion.js` | ✅ Creado | **Estadísticas:** Predicción inteligente de tiempo basada en historial. |
| `back/estadisticas/rachaMapa.js` | ✅ Creado | **Estadísticas:** Algoritmo de racha consecutiva y generación declarativa del mapa de calor (Heatmap). |
| `back/estadisticas/logros.js` | ✅ Creado | **Estadísticas:** Sistema de gamificación e insignias desbloqueables permanentes. |
| `back/estadisticas/graficasEficiencia.js` | ✅ Creado | **Estadísticas:** Gráfica comparativa de barras divergentes en SVG puro. |
| `back/pomodoro/notificaciones.js` | ✅ Creado | **Pomodoro:** Web Audio API (alarma dual 880/1046 Hz), notificaciones y formateo de tiempo. |
| `back/pomodoro/focusPomodoro.js` | ✅ Creado | **Pomodoro:** Máquina de estados Pomodoro (`config`, `enfoque`, `descanso`, `decision`). |
| `back/interfaz/modalCompletar.js` | ✅ Creado | **Interfaz:** Modal interactivo para registrar tiempo real vs planeado. |
| `back/interfaz/flashcards.js` | ✅ Creado | **Interfaz:** Sistema interactivo de flashcards para repaso de conceptos. |
| `back/interfaz/modalesHoras.js` | ✅ Creado | **Interfaz:** Controladores de apertura y cierre de modales de análisis. |
| `back/interfaz/renderApp.js` | ✅ Creado | **Interfaz:** Renderizado declarativo y actualización de selectores en interfaz. |
| `back/app.js` | ⚡ Refactorizado | Reducido de 1,669 a 130 líneas limpias como orquestador central que enlaza los módulos. |
| `fron/index.html` | ⚛️ Migrado | Migrado a punto de montaje React 18 con carga reactiva y fallback offline. |
| `fron/index_vanilla.html` | 🛡️ Creado | Respaldo del frontend vanilla original 100% funcional conectado a los nuevos módulos. |
| `fron/src/App.jsx` | ⚛️ Creado | Componente principal React con gestión de estado global y tema claro/oscuro. |
| `fron/src/components/*` | ⚛️ Creado | Componentes modulares (`Header`, `TaskForm`, `FocusBanner`, `TaskList`, `TaskCard`, modales). |
| `fron/src/hooks/*` | ⚛️ Creado | Custom hooks funcionales (`useTasks`, `usePomodoro`) desacoplados de la vista. |

---

## 🚀 8. Sesión 12-26 Noviembre 2026: Reestructuración Modular, Limpieza de Dependencias y Estabilidad Operativa

### 🎯 Objetivo de la Sesión
Reorganizar la arquitectura de carpetas para reemplazar la nomenclatura técnica prefijada por dominios numerados por nombres semánticos estandarizados (`tareas/`, `estadisticas/`, `pomodoro/`, `desktop/`, `servidor/`, `interfaz/`), corregir importaciones rotas, sanear los archivos `package.json` duplicados y asegurar la ejecución dual fluida tanto en **Electron (Desktop)** como en **Servidor Local Node.js (Web)**.

### 📂 Nueva Estructura Semántica de Directorios en `back/`:

```text
back/
├── app.js                         (Orquestador principal y ciclo de renderizado declarativo)
├── desktop/                       (Entorno de escritorio Electron)
│   ├── main.js                    (Ventana nativa, ciclo de vida, integración IPC)
│   └── preload.js                 (contextBridge seguro con electronAPI)
├── servidor/                      (Backend API REST y servidor HTTP estático)
│   ├── server.js                  (Servidor HTTP nativo en puerto 3000)
│   ├── motor.js                   (Motor funcional Node CommonJS)
│   └── tareas_db.json             (Base de datos persistente JSON)
├── tareas/                        (Gestión de tareas y planificador)
│   ├── estado.js                  (Carga y persistencia en almacenamiento local)
│   ├── maestros.js                (Base pedagógica de profesores y frases motivacionales)
│   └── priorizacion.js            (Cálculo matemático puro del score y sorting)
├── estadisticas/                  (Métricas, predicción y gamificación)
│   ├── metricas.js                (Métricas agregadas con map/filter/reduce)
│   ├── analisisEnfoque.js         (Diagnóstico de enfoque del estudiante)
│   ├── prediccion.js              (Estimación de tiempo basada en historial)
│   ├── rachaMapa.js               (Racha consecutiva y Heatmap de productividad)
│   ├── logros.js                  (Insignias desbloqueables permanentes)
│   └── graficasEficiencia.js      (Gráfica SVG comparativa de horas estimadas vs reales)
├── pomodoro/                      (Sesiones de enfoque y cronómetro)
│   ├── focusPomodoro.js           (Máquina de estados Pomodoro)
│   └── notificaciones.js          (Web Audio API para alarmas duales y notificaciones)
└── interfaz/                      (Componentes declarativos del DOM)
    ├── eventos.js                 (Manejadores de eventos y binding reactivo)
    ├── renderApp.js               (Generación declarativa del HTML)
    ├── modalCompletar.js          (Modal de registro de tiempo completado)
    ├── modalesHoras.js            (Controladores de apertura de métricas)
    └── flashcards.js              (Sistema de flashcards de repaso)
```

### 🔧 Correcciones Técnicas Clave Realizadas:

1. **Centralización y Saneamiento de `package.json`:**
   - Se eliminaron las copias duplicadas de `package.json` en `fron/package.json` y `Pruebas/package.json` que causaban colisiones de dependencias y errores `ENOENT` en npm.
   - Se mantuvo un **único `package.json` en la raíz del proyecto** con las rutas actualizadas:
     - `"main": "back/desktop/main.js"`
     - `"server": "node back/servidor/server.js"`
     - `"web": "node back/servidor/server.js"`

2. **Resolución de Rutas e Importaciones:**
   - **Electron (`back/desktop/main.js`):** Se adaptó la resolución dinámica de ruta para cargar `fron/index_vanilla.html` correctamente sin depender de CDN de frameworks JS externas. Se corrigió la importación del motor hacia `back/servidor/motor.js`.
   - **Servidor Web (`back/servidor/server.js`):** Se ajustó `ROOT_DIR` con `path.join(__dirname, '..', '..')` para que la raíz estática resuelva correctamente la carpeta `fron/` y sirva por defecto `index_vanilla.html`.
   - **Corrección de Erratas en Rutas:** Se reparó el typo `../ponmodoro/` por `../pomodoro/` en `back/interfaz/eventos.js` que impedía la activación de clics en la interfaz (modo oscuro, modales, flashcards).
   - **Sincronización en `fron/src/` y `back/app.js`:** Se actualizaron todas las rutas relativas en componentes React (`TaskForm.jsx`, `ModalCompletar.jsx`, `ModalHorasRealizadas.jsx`, `ModalFlashcards.jsx`) y hooks (`useTasks.js`, `usePomodoro.js`) para apuntar a la nueva estructura.

3. **Manejo de Variable de Entorno en Electron (`ELECTRON_RUN_AS_NODE`):**
   - Se documentó y resolvió el conflicto provocado por `ELECTRON_RUN_AS_NODE=1` en entornos Windows, permitiendo la inicialización limpia de Electron mediante `$env:ELECTRON_RUN_AS_NODE = $null; npm start` en PowerShell.

### 📋 Guía Rápida de Comandos Operativos

| Modalidad | Comando en Terminal (PowerShell desde la raíz) | Resultado |
|---|---|---|
| **Escritorio (Electron)** | `$env:ELECTRON_RUN_AS_NODE = $null; npm start` | Abre la ventana nativa de escritorio aislada con soporte de IPC. |
| **Servidor Web (Local)** | `npm run server` | Inicia el servidor HTTP en `http://localhost:3000` con API REST y Web App. |
| **Frontend React (Vite)** | `npm run react:dev` | Levanta el entorno React en `http://localhost:5173`. |
| **Pruebas Unitarias Python** | `python Pruebas/test_organizador.py -v` | Ejecuta los 38 casos de prueba funcionales verificando transparencia referencial. |
| **Pruebas Unitarias JS** | `npm run test:js` | Ejecuta las 10 pruebas unitarias con `node:test` sobre `back/tareas/priorizacion.js`. |
| **Pruebas Unitarias Rust** | `cargo test` | Ejecuta las 17 pruebas nativas de `src/main.rs` (requiere Rust/Cargo instalado). |
| **Generar Instalador Portable** | `npm run dist:win` | Construye el ejecutable `.exe` portable en la carpeta `dist/`. |

