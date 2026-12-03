# Actualizar NexosOptimatus desde el código

El código de NexosOptimatus es MIT. Las fuentes y materiales incluidos de terceros tienen sus propios créditos en assets. Una actualización de la app y una actualización del árbol de código son cosas distintas.

- En **Acerca de → Buscar ahora**, Nexos consulta las publicaciones de su propio repositorio. Cuando hay una publicación válida, puedes abrir la página de esa versión o el código de su etiqueta. Nexos nunca ejecuta código de una rama ni instala un archivo descargado automáticamente.
- **Abrir código local** abre la copia de desarrollo, si existe. Revisa y guarda los cambios propios antes de sustituir tu copia. Para una versión pública, usa un clon limpio o extrae el código de la etiqueta aprobada en una carpeta nueva. Si ya tienes un clon limpio en la rama principal, git pull --ff-only actualiza sin reescribir los cambios locales; no se usa un reset automático.
- En Windows, comprueba los cambios antes de ejecutar nada: cargo test --locked. Para compilar la app: cargo build --release --locked. Para construir el instalador después: crear-instalador.ps1 -SinCompilarApp, desde PowerShell. No es necesario reinstalar Windows ni cambiar servicios de seguridad.
- Las pruebas de FPS sintéticas validan los cálculos, no una ganancia de FPS. Para comparar, mide la misma partida o escena, con la misma resolución y ajustes gráficos.
