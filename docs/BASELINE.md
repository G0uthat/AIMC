# Fase 0 — Línea base de AIMC

Fecha de verificación: 29 de diciembre de 2026.

## Código de referencia

- Rama de origen: `feature/gallery-preview`.
- Commit: `628852217ec025da2f0b03e98f18c81c24b8ee76`.
- Comparación con main: 46 commits por delante, ninguno por detrás.
- Rust 1.88.0, Windows x64 MSVC; Cargo.lock confirmado.
- eframe/egui 0.31.1; compilación release con LTO thin y una unidad de generación de código.
- Incluye interfaz, preferencias locales, accesibilidad, galería decorativa, perfiles de calidad y vistas previas locales. No incluye sesiones de juego completas.

La rama `feature/gallery-quality` conserva dos commits exclusivos en su historia, pero sus tres perfiles (320 × 200, 480 × 300 y 720 × 450) y pruebas por resolución están incorporados en la versión más reciente. El perfil se representa ahora mediante GalleryQuality en core y se guarda en TOML. No es necesario volver a aplicar esos commits para recuperar esta funcionalidad.

## Resultados comprobados en Windows CI

Ejecución [52510138557](https://github.com/G0uthat/AIMC/actions/runs/52510138557), trabajo 162453567893.

| Comprobación | Resultado |
| --- | --- |
| cargo fmt --all --check | Aprobada |
| cargo clippy --workspace --all-targets --locked -- -D warnings | Aprobada |
| cargo test --workspace --locked | 26 pruebas aprobadas, 0 fallos |
| cargo build --workspace --release --locked --target x86_64-pc-windows-msvc | Aprobada |
| --version en ambos ejecutables | 0.1.1, coincidentes |
| --diagnostics | Aprobada; escritura de registro comprobada, GPU no comprobada |
| Artefacto | 18140296543; ZIP de 8 928 401 bytes |

El tamaño del ZIP incluye ambos ejecutables y no equivale al tamaño individual de aimc.exe. El tamaño de 9,7 MB mencionado en el documento de requisitos es una estimación previa no verificada para este artefacto. Los tiempos de compilación en CI no equivalen a tiempos de arranque de la aplicación.

[Artefacto Windows de referencia](https://github.com/G0uthat/AIMC/actions/runs/52510138557/artifacts/18140296543)

## Mediciones pendientes en un PC Windows físico

| Métrica | Resultado |
| --- | --- |
| Tamaño individual de aimc.exe (bytes) | Pendiente |
| Tiempo de arranque hasta ventana visible (ms) | Pendiente |
| RAM en reposo (MiB) | Pendiente |
| CPU en reposo (%) | Pendiente |
| GPU, controlador y backend efectivo | Pendiente |
| Pruebas visuales a 1280×720 y 1920×1080, DPI 100 % y 150 % | Pendiente |

No se dispone de mediciones de un PC físico para esta revisión. No se declaran mejoras de rendimiento.

### Protocolo reproducible

Extraer ambos ejecutables en una carpeta local, registrar versión y commit del artefacto, modelo de CPU/GPU, RAM, versión de Windows, controlador, resolución y escala. Registrar el tamaño de aimc.exe mediante Propiedades del archivo (bytes). Abrir AIMC sin iniciar otras tareas de la aplicación. Medir el tiempo hasta la primera ventana visible, repitiendo cinco veces y anotando las cinco observaciones y su mediana. Tras 30 segundos sin interacción en Inicio, observar CPU y memoria del proceso durante 60 segundos en Administrador de tareas, con el mismo método en todas las comparaciones. Anotar las observaciones y las condiciones de cada prueba, no inferir resultados de una ejecución de CI. Verificar que el actualizador abra y cierre correctamente, que las preferencias se mantengan tras reiniciar y que el visor y la navegación funcionen.

## Puerta de aceptación de Fase 0

- [x] Compilación de referencia Windows y pruebas aprobadas.
- [x] Comparación de ramas y registro de la línea base disponible.
- [ ] PR de integración validado contra main.
- [ ] Mediciones de hardware real.
- [ ] Integración en main confirmada y CI posterior aprobado.

No se da por cerrada la fase mientras falten estos puntos. No se cambia main desde esta rama. Las siguientes fases se limitan a infraestructura, interfaz, accesibilidad y funcionalidades no bélicas.
