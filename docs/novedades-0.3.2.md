# NexosOptimatus 0.3.2

Corrige la aplicación de presets como L3: comprobación previa de permisos y una sola comprobación de la restauración. Si falla, no se ejecuta ningún ajuste y el registro indica que el preset fue cancelado. Si un ajuste individual falla después, el registro distingue correctos de fallidos.

La restauración respeta las políticas de Windows. Nexos ya no modifica SystemRestorePointCreationFrequency ni activa la protección automáticamente. Si no se crea un punto nuevo, cancela en lugar de considerar válido un punto anterior con el mismo nombre.

Para realizar ajustes del equipo, abre Nexos como administrador y revisa el preset antes de confirmarlo. No desactives la protección para esquivar errores. El panel, los iconos y las utilidades de solo lectura no requieren elevación.
