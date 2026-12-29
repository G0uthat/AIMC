# AIMC

Prototipo nativo para Windows x64 de minijuegos de coordinación visual. Rust, egui y wgpu. Código en desarrollo. Windows CI #2 confirmó compilación release, Clippy, pruebas unitarias y comprobación de versión. La ventana y el rendimiento en hardware real siguen sin validar.

## Estado

Inicio con tema oscuro, sensibilidad general editable, preferencias locales TOML, rachas, prompt personal y verificador independiente de versiones. No hay ejercicios jugables, historial real ni conexión a un proveedor de IA todavía.

## Compilar en Windows

Instalar Rust con rustup y Visual Studio Build Tools (desarrollo de escritorio con C++ y Windows SDK).

```powershell
cargo generate-lockfile
cargo fmt --all
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked --target x86_64-pc-windows-msvc
```

Conservar Cargo.lock después de validar. CI genera el lockfile si falta y guarda Cargo.lock y los fuentes formateados como artefacto aimc-bootstrap. Solo tras un CI exitoso de un push a main, un trabajo separado intenta confirmar estos archivos en Git, sin forzar el push. El empaquetado exige el lockfile confirmado en Git. Si el trabajo de persistencia falla, descargar el artefacto y confirmar los archivos manualmente. La compilación prevista produce aimc.exe y aimc-updater.exe.

## Actualizaciones

El verificador consulta GitHub Releases por HTTPS a solicitud del usuario, compara versiones y abre las descargas en el navegador. No instala automáticamente. Las publicaciones son manuales tras validar los artefactos de Actions en Windows. No subir tokens, claves, configuración personal ni archivos de %APPDATA%.

Para publicar, actualizar la versión del workspace y Cargo.lock, validar, crear una etiqueta vX.Y.Z coincidente, descargar y probar los artefactos de Actions, y publicar una Release con el ZIP y su SHA-256. La suma comprueba integridad, no sustituye la firma digital. Mantener los dos ejecutables juntos y los datos locales separados.

## Limitaciones

eframe es un envoltorio temporal de egui/wgpu. Pendientes: integración directa de winit/wgpu, fallback gráfico, historial real, escenarios originales, ejercicios, IA, firma digital, instalación automática y rollback. No se distribuyen fuentes del sistema ni recursos de terceros sin autorización.

## Diagnóstico de inicio

La aplicación intenta registrar el arranque, cierre y errores de ventana en `%APPDATA%/AIMC/logs/startup.log`, con alternativa en la carpeta temporal si no se puede escribir en APPDATA. El error también se muestra en la consola. No se escriben los prompts ni preferencias en este registro. La recuperación gráfica automática y un diálogo de error independiente siguen pendientes de implementación y validación.

Para verificar la escritura de registros sin abrir una ventana gráfica, ejecutar `aimc.exe --diagnostics` desde PowerShell. Este modo no verifica la GPU y no usa la red.

## Interfaz visual (en revisión)

Inicio y Ejercicios comparten una biblioteca de seis vistas previas con miniaturas vectoriales propias, búsqueda y filtros por categoría. La navegación Inicio, Ejercicios, Historial y Ajustes es funcional. La selección y duración de 30/60 s se mantienen durante la ejecución; no se inicia una partida todavía. Historial y progreso muestran estados vacíos sin estadísticas ficticias. Los ajustes locales de sensibilidad general, rachas y prompt conservan el guardado existente.

La cuadrícula se adapta a una, dos o tres columnas según el espacio lógico disponible. La validación visual a 1280×720 y 1920×1080 con DPI de Windows de 100–150 % queda pendiente. No se incorporaron imágenes externas ni nuevas dependencias.

## Portadas volumétricas

Las seis vistas previas utilizan ilustraciones originales con perspectiva arquitectónica, suelo, paredes, sombras y esferas mate. Son ilustraciones estáticas dibujadas por egui, no escenas 3D interactivas ni ejercicios 2D. No se necesitan archivos externos, y no se incluye ningún recurso de otros juegos. El renderizado de mallas 3D real sigue pendiente.

El directorio `assets/art/` incluye una escultura esférica sobre pedestal en formato OBJ/MTL, con geometría y materiales originales. Es un recurso decorativo que puede abrirse en un visor 3D; aún no está cargado por AIMC.

## Selección múltiple y portadas animadas

Las tarjetas completas alternan la selección, sin botones individuales. El borde y la línea inferior indican qué elementos están incluidos. El brillo sigue el cursor; la animación cambia únicamente la iluminación decorativa de la portada. La barra inferior abre una lista temporal ordenada con duración inicial de 40 segundos, ajuste general o individual, cambio de color de portada, velocidad de animación, reordenación y eliminación. La lista no ejecuta sesiones todavía. Las referencias multimedia se conservan únicamente en memoria: no se descargan, interpretan ni reproducen. Las preferencias de ánimo se encuentran en una sección plegable de Ajustes, con el prompt local existente; no hay conexión API ni mensajes automáticos aún. Los iconos laterales reservan un espacio independiente del texto. No se han añadido dependencias.

## Visor de entornos 3D

Desde Inicio, «Explorar galería 3D» abre tres escenas originales de exposición: Galería esmeralda, Jardín geométrico y Pabellón. Las mallas se generan localmente, sin descargas ni dependencias nuevas. Un rasterizador por software con proyección ortográfica, iluminación por caras y búfer de profundidad produce una textura de 480 × 300 que egui presenta mediante su backend gráfico. Se actualiza al cambiar de escena o girar la vista exterior en pasos de 45°. No es un motor de juego ni un renderizador 3D GPU dedicado. Los modelos no incluyen simulaciones de combate. El flujo de partidas, importación multimedia y API sigue pendiente. El visor incluye una prueba de presupuesto geométrico y de producción de píxeles visibles; la ejecución y el rendimiento reales se deben verificar.
