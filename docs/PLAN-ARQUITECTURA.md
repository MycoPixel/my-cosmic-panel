# Plan de arquitectura y desarrollo: My Cosmic Panel

**Estado del documento:** plan de trabajo activo  
**Alcance:** convertir My Cosmic Panel en un panel y dock de escritorio utilizables de forma independiente en COSMIC, conservando el applet como vía opcional de integración/configuración.

Este plan distingue entre código implementado, código pendiente y comportamiento que solo puede considerarse terminado después de probarlo en una sesión real de COSMIC. Que el proyecto compile o que CI pase no demuestra por sí solo que las superficies Wayland se comporten correctamente.

## 1. Objetivo final

My Cosmic Panel debe ofrecer una experiencia de escritorio propia, con dos componentes que puedan funcionar juntos o por separado:

- **Panel:** barra de escritorio persistente, configurable en posición, tamaño, contenido y monitor.
- **Dock:** lanzador persistente e independiente, configurable en posición, comportamiento y aplicaciones fijadas.
- **Modo híbrido:** panel y dock activos simultáneamente.
- **Modo solo panel** y **modo solo dock**.
- **Estilos visuales:** COSMIC, macOS, Windows y GNOME, aplicados a los componentes reales y no únicamente a una vista previa.

El programa independiente debe poder iniciarse con la sesión del usuario, recuperar la configuración guardada y mantener las superficies activas durante toda la sesión. La interfaz de configuración no debe ser el proceso que determina la vida útil del panel o del dock.

## 2. Principios de arquitectura

1. **Separar el ciclo de vida del escritorio del de configuración.** Cerrar una ventana de ajustes no debe cerrar las superficies.
2. **Mantener un proceso propietario claro.** Una instancia independiente administra las superficies y evita duplicarlas si se vuelve a lanzar.
3. **Restaurar configuración al iniciar.** El modo, estilo, bordes, monitores, auto-hide y preferencias deben recuperarse desde la configuración persistente.
4. **Conservar el applet como integración opcional.** El applet puede abrir ajustes o actuar como acceso al administrador, pero no debe ser requisito para que el panel/dock independientes funcionen.
5. **Degradación explícita.** Si el compositor no ofrece un protocolo o capacidad, informar qué función no está disponible; no simular que funcionó.
6. **Compatibilidad antes que sustitución.** No desactivar ni ocultar automáticamente el panel nativo COSMIC. La sustitución se documentará y se probará como una elección del usuario.
7. **Validación real.** Los protocolos, el anclaje, el auto-hide y el comportamiento multi-monitor requieren pruebas en COSMIC/Wayland real.

## 3. Etapas de desarrollo

### Etapa 1 — Entrada independiente y restauración inicial

**Objetivo:** permitir que el proyecto se ejecute como aplicación de escritorio independiente, además de su modalidad actual de applet.

Trabajo:
- Añadir una entrada de ejecución independiente, por ejemplo `my-cosmic-panel --standalone`.
- Mantener intacta la entrada de applet existente.
- Cargar la configuración persistente antes de crear las superficies.
- Crear al inicio las superficies que correspondan al modo guardado: Hybrid, Panel only o Dock only.
- Mantener un estado/ventana de diagnóstico independiente del ciclo de vida de las superficies.

**Criterios de aceptación:**
- El modo applet sigue compilando y funcionando como antes.
- El modo independiente inicia sin necesitar que el usuario pulse «Open panel» o «Open dock» en el popup.
- Se crean solo las superficies correspondientes al modo configurado.
- La inicialización y los errores de creación de superficies quedan registrados de forma comprensible.

**Estado:** primera implementación preparada en el PR [#1](https://github.com/MycoPixel/my-cosmic-panel/pull/1). Pendiente de CI y revisión de compatibilidad de API; todavía no validada en una sesión COSMIC real.

### Etapa 2 — Ciclo de vida persistente y control de instancia

**Objetivo:** hacer que panel y dock sean servicios de sesión estables, no ventanas experimentales que dependan del popup.

Trabajo:
- Separar el cierre de la ventana de configuración del cierre del proceso y de las superficies.
- Definir comportamiento explícito al cerrar la ventana principal, cerrar sesión o recibir una señal de terminación.
- Evitar instancias duplicadas y superficies repetidas al iniciar el programa más de una vez.
- Permitir reiniciar/recrear superficies al cambiar modo, borde, monitor o configuración relevante.
- Asegurar que los errores de una superficie no derriben innecesariamente la otra.
- Añadir registro de estado y diagnóstico para superficies, outputs y protocolos disponibles.

**Criterios de aceptación:**
- Cerrar ajustes deja el panel/dock funcionando.
- Una segunda invocación no crea una segunda copia del panel/dock.
- Cambiar entre Hybrid, Panel only y Dock only actualiza las superficies sin dejar superficies huérfanas.
- La salida del proceso limpia correctamente los recursos.

### Etapa 3 — Inicio automático de sesión e instalación

**Objetivo:** iniciar el panel/dock automáticamente al entrar al escritorio.

Trabajo:
- Añadir una entrada de aplicación independiente y un archivo de autostart XDG para la sesión.
- Incorporar opciones claras para activar/desactivar el inicio automático.
- Actualizar instalación, desinstalación y paquetes RPM/DEB para instalar y retirar los archivos adecuados.
- Definir comandos de diagnóstico y arranque manual.
- Verificar que el inicio automático no lance simultáneamente el applet y la instancia independiente como dos paneles.

**Criterios de aceptación:**
- El usuario puede activar y desactivar el inicio automático desde ajustes.
- Tras cerrar sesión y volver a entrar, se restaura la disposición configurada.
- Desinstalar elimina los archivos de autostart instalados, sin borrar la configuración personal salvo que se solicite expresamente.
- Los paquetes Fedora y Debian contienen los archivos correctos.

### Etapa 4 — Aplicación de configuración propia

**Objetivo:** proporcionar una interfaz completa para administrar el panel y el dock sin depender del popup del applet.

Trabajo:
- Crear una ventana de ajustes independiente, con secciones para General, Panel, Dock, Apariencia, Aplicaciones y Diagnóstico.
- Permitir configurar modo, estilo, borde, tamaño, espaciado, monitores, auto-hide y visibilidad de cada elemento.
- Mantener favoritos, orden, búsqueda y lanzamiento de aplicaciones.
- Mostrar las capacidades reales detectadas del compositor y explicar las opciones no disponibles.
- Aplicar cambios en vivo cuando sea seguro y ofrecer reinicio/recreación de superficie cuando sea necesario.
- Mantener la configuración persistente compatible con las versiones existentes.

**Criterios de aceptación:**
- Todas las opciones principales pueden editarse desde la aplicación independiente.
- Los cambios persisten después de reiniciar sesión.
- La interfaz diferencia claramente entre una preferencia guardada y una función que el compositor no admite.
- El popup del applet y la aplicación independiente no mantienen configuraciones divergentes.

### Etapa 5 — Panel y dock como componentes de escritorio completos

**Objetivo:** completar la experiencia funcional, no solo el aspecto visual.

Trabajo del panel:
- Reloj y fecha.
- Selector de espacios de trabajo cuando el protocolo esté disponible.
- Indicadores de aplicaciones abiertas y acceso a ventanas.
- Indicadores de sistema disponibles y estados de error.
- Alineación, zonas y comportamiento adaptables a cada estilo.

Trabajo del dock:
- Favoritos persistentes y reordenables.
- Indicadores de aplicaciones en ejecución.
- Enfoque/activación de ventanas existentes y lanzamiento de aplicaciones.
- Auto-hide, zona de activación y posición configurables.
- Comportamiento consistente con teclado y pantalla táctil cuando el entorno lo permita.

Trabajo compartido:
- Soporte multi-monitor y reconexión de pantallas.
- Escalado y tamaños adecuados a distintas densidades.
- Accesibilidad, foco y navegación por teclado.
- Gestión de protocolos Wayland opcionales sin bloquear las funciones básicas.

**Criterios de aceptación:**
- Panel y dock son utilizables en el trabajo cotidiano y no dependen de la ventana de ajustes.
- Las funciones que dependen de protocolos COSMIC se prueban en una versión de COSMIC identificada.
- Los cuatro estilos cambian la presentación de las superficies reales, no solo la vista previa.

### Etapa 6 — Convivencia y sustitución controlada del panel nativo

**Objetivo:** permitir que el usuario elija si usa My Cosmic Panel junto al panel COSMIC o como alternativa principal.

Trabajo:
- Documentar cómo desactivar/ocultar el panel nativo mediante mecanismos soportados por COSMIC, si existen.
- Investigar si COSMIC ofrece una API o mecanismo oficial para registrar un panel alternativo; no asumir que layer-shell equivale a reemplazo nativo.
- Definir un procedimiento reversible para probar My Cosmic Panel como panel principal.
- Evitar modificar automáticamente configuraciones del escritorio o desactivar componentes del sistema.
- Documentar recuperación si el panel personalizado no inicia.

**Criterios de aceptación:**
- El usuario puede volver al panel nativo sin perder la sesión ni su configuración.
- No se afirma compatibilidad de reemplazo hasta verificarla en la versión de COSMIC documentada.
- Se puede elegir convivencia, panel personalizado o dock independiente.

### Etapa 7 — Validación, estabilidad y publicación

**Objetivo:** entregar versiones reproducibles y con limitaciones conocidas.

Trabajo:
- Mantener CI para compilación, pruebas unitarias, metadatos y paquetes.
- Añadir pruebas automatizadas de configuración, ciclo de vida y prevención de instancias duplicadas cuando sea posible.
- Ejecutar pruebas manuales en COSMIC real para anclaje, auto-hide, monitores, ventanas, workspaces, teclado y táctil.
- Probar actualización desde la configuración de versiones anteriores.
- Documentar versiones de COSMIC, compositor y protocolos usadas.
- Publicar RPM/DEB y notas de versión solo después de validar los criterios de aceptación.

**Criterios de aceptación:**
- CI pasa en la revisión que se va a publicar.
- La checklist de runtime se ejecuta en una sesión COSMIC real y se registran resultados.
- Los problemas conocidos y las funciones no soportadas se indican en las notas de versión.

## 4. Matriz de validación en COSMIC

| Área | Qué comprobar |
|---|---|
| Inicio | Inicio manual y automático; restauración de modo y preferencias |
| Ciclo de vida | Cerrar ajustes, cerrar proceso, volver a abrir, evitar duplicados |
| Panel | Bordes superior/inferior/laterales, reserva de espacio y visibilidad |
| Dock | Posición, lanzamiento, favoritos, foco y auto-hide |
| Wayland | Protocolos disponibles, errores y recuperación |
| Monitores | Activo, todos, monitor específico y hotplug |
| Ventanas | Seguimiento, activar y cerrar cuando esté soportado |
| Workspaces | Lectura y cambio cuando esté soportado |
| Entrada | Teclado, ratón y táctil |
| Instalación | RPM, DEB, autostart, actualización y desinstalación |
| Convivencia | Panel nativo visible y procedimiento reversible de sustitución |

Cada ejecución de la checklist debe registrar la versión de COSMIC, distribución, sesión/compositor, monitores y resultado de cada prueba.

## 5. Fuera de alcance hasta validar la base

- Desactivar automáticamente el panel nativo de COSMIC.
- Afirmar que cualquier compositor Wayland soporta todos los protocolos utilizados.
- Añadir más indicadores o efectos visuales antes de estabilizar el ciclo de vida.
- Declarar que el proyecto es un reemplazo completo de `cosmic-panel` solo porque las superficies layer-shell se abren.

## 6. Orden de trabajo inmediato

1. Revisar CI y compatibilidad de la entrada independiente de la Etapa 1.
2. Corregir cualquier fallo antes de sumar cambios.
3. Implementar el ciclo de vida persistente y la prevención de instancias duplicadas.
4. Añadir autostart y empaquetado.
5. Desarrollar la configuración independiente.
6. Completar y validar las funciones de panel/dock.
7. Investigar y documentar la sustitución reversible del panel nativo.

**Regla de avance:** una etapa se considera terminada únicamente cuando sus criterios de aceptación están cumplidos. CI verde es necesario para los cambios de código, pero no reemplaza la validación de runtime en COSMIC.
