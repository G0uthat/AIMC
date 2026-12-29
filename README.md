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

Cargo.lock ya está confirmado en Git. CI exige el lockfile y trabaja con permisos de lectura, sin modificar la rama. Actualizar el lockfile explícitamente cuando cambien las dependencias. La compilación prevista produce aimc.exe y aimc-updater.exe.

## Actualizaciones

El verificador consulta GitHub Releases por HTTPS a solicitud del usuario, compara versiones y abre las descargas en el navegador. No instala automáticamente. Las publicaciones son manuales tras validar los artefactos de Actions en Windows. No subir tokens, claves, configuración personal ni archivos de %APPDATA%.

Para publicar, actualizar la versión del workspace y Cargo.lock, validar, crear una etiqueta vX.Y.Z coincidente, descargar y probar los artefactos de Actions, y publicar una Release con el ZIP y su SHA-256. La suma comprueba integridad, no sustituye la firma digital. Mantener los dos ejecutables juntos y los datos locales separados.

## Limitaciones

eframe es un envoltorio temporal de egui/wgpu. Pendientes: integración directa de winit/wgpu, fallback gráfico, historial real, escenarios originales, ejercicios, IA, firma digital, instalación automática y rollback. No se distribuyen fuentes del sistema ni recursos de terceros sin autorización.

## Diagnóstico de inicio

La aplicación intenta registrar el arranque, cierre y errores de ventana en `%APPDATA%/AIMC/logs/startup.log`, con alternativa en la carpeta temporal si no se puede escribir en APPDATA. El error también se muestra en la consola. No se escriben los prompts ni preferencias en este registro. La recuperación gráfica automática y un diálogo de error independiente siguen pendientes de implementación y validación.

Para verificar la escritura de registros sin abrir una ventana gráfica, ejecutar `aimc.exe --diagnostics` desde PowerShell. Este modo no verifica la GPU y no usa la red.

## Interfaz visual (en revisión)

Inicio y Ejercicios comparten una biblioteca de seis vistas previas con miniaturas vectoriales propias, búsqueda y filtros por categoría. La navegación Inicio, Ejercicios, Historial y Ajustes es funcional. La selección múltiple y duración individual (40 s por defecto) se mantienen durante la ejecución; no se inicia una partida todavía. Historial y progreso muestran estados vacíos sin estadísticas ficticias. Los ajustes locales de sensibilidad general, rachas y prompt conservan el guardado existente.

La cuadrícula se adapta a una, dos o tres columnas según el espacio lógico disponible. La validación visual a 1280×720 y 1920×1080 con DPI de Windows de 100–150 % queda pendiente. No se incorporaron imágenes externas ni nuevas dependencias.

## Portadas volumétricas

Las seis vistas previas utilizan ilustraciones originales con perspectiva arquitectónica, suelo, paredes, sombras y esferas mate. Son ilustraciones estáticas dibujadas por egui, no escenas 3D interactivas ni ejercicios 2D. No se necesitan archivos externos, y no se incluye ningún recurso de otros juegos. El visor decorativo separado renderiza mallas 3D por software; las portadas siguen siendo ilustraciones.

El directorio `assets/art/` incluye una escultura esférica sobre pedestal en formato OBJ/MTL, con geometría y materiales originales. Es un recurso decorativo que puede abrirse en un visor 3D; aún no está cargado por AIMC.

## Selección múltiple y portadas animadas

Las tarjetas completas alternan la selección, sin botones individuales. El borde y la línea inferior indican qué elementos están incluidos. El brillo sigue el cursor; la animación cambia únicamente la iluminación decorativa de la portada. La barra inferior abre una lista temporal ordenada con duración inicial de 40 segundos, ajuste general o individual, cambio de color de portada, velocidad de animación, reordenación y eliminación. La lista no ejecuta sesiones todavía. Las referencias multimedia se conservan únicamente en memoria: no se descargan, interpretan ni reproducen. Las preferencias de ánimo se encuentran en una sección plegable de Ajustes, con el prompt local existente; no hay conexión API ni mensajes automáticos aún. Los iconos laterales reservan un espacio independiente del texto. No se han añadido dependencias.

## Visor de entornos 3D

Desde Inicio, «Explorar galería 3D» abre tres escenas originales de exposición: Galería esmeralda, Jardín geométrico y Pabellón. Las mallas se generan localmente, sin descargas ni dependencias nuevas. Un rasterizador por software con proyección ortográfica, iluminación por caras y búfer de profundidad produce una textura de 480 × 300 que egui presenta mediante su backend gráfico. Se actualiza al cambiar de escena o girar la vista exterior en pasos de 45°. No es un motor de juego ni un renderizador 3D GPU dedicado. Los modelos no incluyen simulaciones de combate. El flujo de partidas, importación multimedia y API sigue pendiente. El visor incluye una prueba de presupuesto geométrico y de producción de píxeles visibles; la ejecución y el rendimiento reales se deben verificar.

## Auditoría de la base

- `core`: lógica y preferencias sin dependencias gráficas ni de almacenamiento.
- `platform`: configuración TOML, respaldo, escritura mediante archivo temporal y diagnóstico. Las configuraciones con versión superior a la admitida no se restauran ni sobrescriben mediante load/save; no hay bloqueo entre procesos concurrentes.
- `render`: tema, navegación, biblioteca, cola temporal y visor decorativo sin operaciones de red ni archivos personales.
- `app`: ventana, coordinación de preferencias y arranque del verificador.
- `updater`: verificación semántica de versiones a petición del usuario, sin instalación automática.

### Criterio de validación antes de fusionar

1. CI del commit exacto: formato, Clippy, pruebas, compilación release, versiones coincidentes y diagnóstico.
2. Prueba manual de Inicio, navegación, biblioteca, selección múltiple, edición de cola y conservación de preferencias tras reiniciar.
3. Abrir las tres escenas, girar el visor y verificar imagen, resolución y rendimiento en un equipo real.
4. Abrir el verificador desde AIMC y comprobar el estado sin publicaciones o conexión; probar ambos ejecutables juntos.
5. Verificar interfaz a 1280×720 y 1920×1080, DPI 100–150 %.

La aprobación de CI no sustituye las pruebas visuales ni valida la GPU. No hay motor de juego completo, historial real, reproducción multimedia ni API de ánimo conectada.

## Importación de arte integrado

El visor incorpora una cuarta exposición, «Escultura OBJ», que carga directamente los archivos originales `assets/art/gallery.obj` y `gallery.mtl` incluidos en el ejecutable. Se admiten posiciones, caras de tres o cuatro vértices, índices positivos y colores difusos Kd del material. El lector rechaza índices inválidos, valores no finitos y geometría fuera del presupuesto. No abre rutas externas ni descarga recursos; no es todavía un importador GLB/GLTF general. El visor sigue usando el rasterizador por software con textura en caché. Las pruebas verifican el modelo original, la triangulación, entradas incorrectas y la producción de píxeles visibles.

## Accesibilidad: movimiento reducido

En Ajustes, «Reducir movimiento» desactiva el brillo que sigue al cursor y la animación decorativa de las portadas, también en la lista de selección. La selección y el borde estático de foco/hover se mantienen. La velocidad de animación se deshabilita mientras se reduce movimiento. Guardar preferencias conserva esta opción en config.toml (esquema 3); los esquemas 1 y 2 se leen con el valor predeterminado desactivado, y se conserva la protección de versiones futuras. No altera los tiempos de actividad ni añade dependencias. El alcance no incluye todas las animaciones internas de egui.

## Preferencias gráficas persistentes

Los perfiles Baja (320 × 200), Media (480 × 300) y Alta (720 × 450) del visor están disponibles también en Ajustes. La configuración TOML versión 4 conserva la calidad junto con movimiento reducido. En Ajustes se guarda con «Guardar preferencias»; en el visor, cambiar la calidad solicita el guardado mediante el flujo existente. Las versiones 1–3 siguen siendo compatibles; una clave de calidad desconocida usa Media sin descartar el resto de las preferencias. El visor invalida su textura cuando cambia el perfil, incluso desde Ajustes. El render sigue siendo por software, sin dependencias nuevas. Se incluyen pruebas de claves, persistencia y migración.

## Vista previa multimedia local de la galería

La galería incluye una secuencia animada de ocho imágenes del OBJ original, a 320 × 200 y un intervalo de 400 ms por imagen (3,2 s por vuelta nominal). Reproducción manual, pausa, restablecimiento y pausa automática al abandonar la galería. Con movimiento reducido activo se muestra únicamente la primera imagen y se deshabilita la reproducción. Cada imagen se genera una sola vez por ejecución y se conserva en caché; el reproductor no solicita repintados periódicos al estar detenido. La secuencia es local y no requiere red, códecs ni dependencias nuevas. El máximo nominal de las ocho texturas RGBA es 2 048 000 bytes, sin contar sobrecargas del backend. Pruebas de avance, pausa, vuelta y reinicio. No es todavía un lector de archivos GIF/MP4 externos ni reproduce clips de ejercicios.
