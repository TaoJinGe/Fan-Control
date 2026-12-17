# AI Coding Rules — reglas del proyecto

<!-- AI Coding Rules v2.5 | locale: es | upstream: TaoJinGe/AI-Coding-Rules | release: v2.5 -->
Lee las secciones 0–8 antes de editar; las secciones 9–13 solo cuando sean aplicables. AGENTS.md es la entrada de ejecución, no una segunda fuente de reglas. Ninguna regla autoriza acciones fuera de la solicitud del usuario.

## 0. Propiedades y aplicabilidad

| Propiedad | Valor | Alcance |
| --- | --- | --- |
| Idioma de trabajo | Español | Documentos internos, índices, todo |
| Tipo de proyecto | Pendiente | Pendiente |
| SEO | Pendiente | Pendiente |
| Navegación en pestaña nueva | Pendiente | Pendiente |
| README público multilingüe | Pendiente | Pendiente |
| Publicación de instaladores | Pendiente | Pendiente |
| Actualización automática | Pendiente | Pendiente |
| Autorización de commit Git | No autorizada | Proyecto y rama indicada |
| Autorización de push Git | No autorizada | Proyecto y remoto/rama indicados |
| Autorización de release formal | No autorizada | Proyecto y destino indicado |
| Política de release | Manual | Publicar tras cada push aceptado en rama de release (activación explícita) |
| Localización de notas de release | Pendiente | Notas formales |

- Registra propiedades reales tras la incorporación de índices y antes del desarrollo funcional. Tipos: web, escritorio, móvil, servidor, biblioteca, CLI u otros; pueden coexistir.
- Indica activado, desactivado, parcial (con área), no aplicable o pendiente. No deduzcas necesidades de la tecnología: HTML/WebView no implica SEO.
- Consulta propiedades antes de modificar y verifica después. Pregunta solo por incógnitas pertinentes; no actives funciones opcionales sin confirmar ni bloquees trabajo ajeno.
- Cambia propiedades establecidas solo por solicitud expresa. Al actualizar la plantilla conserva propiedades y extensiones reales.
- Usa el idioma de trabajo para documentación interna; la localización pública y de interfaz es independiente. No traduzcas obligatoriamente documentos internos.

- Activa SEO en páginas públicas destinadas a indexación; en proyectos mixtos evalúa por separado sitio público, contenido público y área autenticada.
- La navegación en pestaña nueva es independiente del SEO; publicar instaladores y actualizar automáticamente también son decisiones separadas.
- Guarda las propiedades en Git; registra requisitos explícitos sin preguntar repetidamente.

- Identificadores y directorios fijos: `code-map` (mapa de código), `flow-map` (mapa funcional), `todo` (gestión de tareas). Usa estos nombres exactos en minúsculas al referirte a mecanismos o rutas en documentos; no alternes grafías. Las explicaciones no cambian rutas. No renombres marcas existentes en comentarios de código por esta convención.

### 0.1 Autorización y alcance del proyecto

- Autoriza commit, push y release formal por separado: sin autorización, una vez o permanente. Registra autorización permanente solo si el usuario la concede explícitamente, en propiedades/notas necesarias, con fecha, repositorio, remoto, rama, operaciones, condiciones y excepciones. No heredes permisos de otros repositorios ni los deduzcas de herramientas, funciones activadas o acciones pasadas. Usuario puede revocar o limitar en cualquier momento; última instrucción explícita prevalece; tras revocar vuelve a autorización puntual.
- Dentro de autorización permanente válida no se repite confirmación. Confirma antes trabajo fuera de alcance, migración de alto riesgo, cambios incompatibles, versión mayor o pausa explícita. No incluye force-push, reescribir historia, eludir protección, borrar datos del usuario, visibilidad o despliegue salvo autorización separada explícita y segura. Inicialización mantiene permiso limitado único de sección 1; actualización de reglas solo local según 1.3, sin commit/push automático por permiso permanente.
- Conserva texto opcional desactivado/no aplicable, omite solo ejecución. Sincronización de plantilla preserva propiedades confirmadas, restricciones y permisos. Si política o autorización de release es relevante, lee 13.2 incluso sin instaladores; otras secciones según aplicabilidad.

## 1. Alcance, navegación y ejecución

- Objetivo: localizar con precisión, limitar cambios y contexto, preservar funciones y conservar conocimiento.
- Antes de editar, lee reglas obligatorias y opcionales pertinentes, recupera todo relacionado, navega índice general de código → índice detallado de código y índice general de flujos → índice detallado de flujos, y lee diseños relevantes.
- Analiza archivos, FLOW_ID, flujos nuevos/obsoletos, interfaces, datos, estado, permisos, zonas comunes, compilación, despliegue y dependencias. Lee el mínimo código necesario y amplía según referencias reales, sin límite fijo de archivos.
- Define cambios de producto/técnica y criterios de aceptación proporcionados. Crea/actualiza todo antes de editar código funcional. Explica motivo, alcance, migración y verificación de cambios amplios o riesgosos y obtén autorización.
- Modifica solo lo necesario, verifica cada cambio y regresiones; sincroniza índices, diseños y comentarios afectados; ejecuta comprobaciones aplicables, marca todo verificado, archiva e informa.
- Prohibido leer todo el código o todos los índices sin necesidad, releer contenido conocido sin cambios o ampliar refactorizaciones. Se permite búsqueda dirigida, listado y recorrido programático de metadatos; no vuelques todo el código al contexto.
- Incorporación inicial, auditoría global autorizada o análisis necesario pueden ampliar lectura; justifica y filtra resultados.
- Si faltan reglas o son ilegibles, detén ediciones e informa. Si faltan índices, crea o repara solo índices reales y todo de incorporación, sin editar código funcional ni inventar. Los proyectos nuevos de la plantilla siguen el cierre de inicialización de abajo; otros proyectos existentes requieren informe y aprobación antes de desarrollar. Un proyecto vacío puede no tener flujos.
- Una solicitud explícita de adopción/refactorización completa incluye índices reales, evaluación de tamaño/responsabilidad de archivos editables en alcance, cambios acordados y verificación. Crear mapas no equivale a conformidad completa ni autoriza refactorizar.

### 1.1 Orden obligatorio de ejecución

1. Lee AGENTS.md, reglas obligatorias y secciones aplicables.
2. Recupera todo abierto relacionado y progreso verificado.
3. Localiza primero el área con índice general de código y luego archivos con índice detallado de código; consulta índice general de flujos y índice detallado de flujos para comportamiento; lee diseño pertinente.
4. Lee código mínimo necesario, completa análisis de impacto, determina módulos y actualizaciones de mapas/diseño/pruebas.
5. Define plan y aceptación, crea/actualiza todo y luego edita código funcional.
6. Implementa, verifica y marca cada punto; sincroniza mapas/diseño/comentarios y ejecuta comprobaciones necesarias.
7. Archiva todo tras aceptación; guarda progreso verificado según 6.2, ejecuta políticas de release aplicables autorizadas e informa comprobaciones fallidas u omitidas.

- No omitas mapas pertinentes para adivinar ubicaciones o editar. Repara solo mapas faltantes/desactualizados pertinentes; lectura dirigida no es escaneo total.
- No modifiques código funcional antes de completar análisis y todo.
- Identifica archivos, FLOW_ID, zonas comunes/contratos externos y qué índice general de código, índice detallado de código, índice general de flujos y índice detallado de flujos deben actualizarse.
- Registra estado real y aceptación en el todo de incorporación. Los proyectos nuevos de la plantilla siguen las verificaciones del cierre de inicialización; otros requieren aprobación. Los mapas de flujo vacíos son válidos sin funciones; no repitas incorporación.
- Para conformidad completa solicitada, no declares éxito solo por crear mapas; realiza reestructuración autorizada y verificación, informa excepciones y problemas pendientes individualmente.
- Antes de modificar cualquier archivo gestionado (fuente, configuración, scripts, docs, etc.), analiza impacto proporcional al riesgo. Cambios de comportamiento requieren comprobar entradas, áreas comunes, contratos, estado, datos y dependencias. Tareas documentales de bajo riesgo se simplifican, sin análisis ajeno. No edites antes de análisis y preparación de todo aplicable; incorporación, reparación de índices y actualización de reglas siguen procedimientos propios sin ampliar autorización.


- Tras la incorporación deben existir `docs/code-map/INDEX.md` y `docs/flow-map/INDEX.md`; una entrada válida que documenta estado vacío no se considera ausente.

- **Primera inicialización de proyecto nuevo de plantilla (autorización limitada única)**: La solicitud explícita de inicializar autoriza instalar reglas elegidas, eliminar copias de plantilla verificadas intactas y directorios de idioma vacíos, convertir README, crear mapas reales y todo, actualizar descripción del repositorio objetivo, hacer commit y push normal de estos cambios. No requiere segunda aprobación. Prevalecen límites explícitos (solo local, sin push, etc.). No autoriza migraciones de proyectos existentes, desarrollo posterior, releases, despliegues ni otros repositorios.
- Crea o recupera todo de incorporación: idioma, versión, base fiable de plantilla original, repositorio remoto objetivo y rama predeterminada, commit inicial, alcance autorizado, rutas permitidas, verificación de pasos y estado de push. Verifica proyecto nuevo propio de plantilla, nunca plantilla de origen (incluido nombre anterior, sin distinguir mayúsculas); direcciones de lectura y push deben identificar el mismo repositorio y rama actual ser la predeterminada. Primera ejecución exige árbol limpio, sincronizado y origen demostrable. Al recuperar, solo cambios registrados; detén operación afectada e informa cambios del usuario, divergencia remota o ambigüedad. HEAD actual solo no prueba archivos intactos.
- Instala reglas, convierte README intacto y conserva contenido personalizado. Compara cada archivo de idioma y README alternativo con base fiable antes de eliminar; elimina fuente AGENTS.md elegida después de instalar en raíz. Inspecciona sistema de archivos real, incluidos ocultos, y elimina subdirectorios de idioma vacíos de abajo arriba y languages vacío; Git no rastrear directorios vacíos no justifica omitir. Conserva directorios no vacíos con archivos del usuario e informa por qué; sin borrado recursivo forzado. Recupera originales faltantes desde base fiable; no inventes reglas ni sobrescribas cambios.
- Crea entradas reales de ambos mapas y subíndices necesarios; verifica cobertura, enlaces, versión/idioma, README, limpieza, todo, ausencia de secretos y cambios funcionales. En GitHub, si description de About objetivo está vacía o es demostrablemente la original de plantilla, reemplázala por información confirmada; si solo conoces nombre del repositorio, usa ese nombre, sin inventar funciones ni estado. Conserva descripción personalizada; no cambies homepage, topics, visibilidad ni otros ajustes. Verifica resultado con herramientas GitHub ya autorizadas; falta de permiso o verificación es bloqueo, no ampliación de permisos ni éxito. Ajustes exclusivos GitHub no aplican a otros remotos.
- Tras aceptación local y verificación aplicable de descripción remota, archiva todo (indica verificación remota pendiente), prepara solo rutas permitidas, revisa diff por alcance y secretos, haz commit y push normal sin force a rama predeterminada verificada. Antes de push revisa commits remotos inesperados; nunca sobrescribas trabajo remoto, eludas protección, reescribas historia, cambies remoto ni crees release. Consulta commit y árbol remotos reales después de push, verifica igualdad con HEAD local, árbol limpio, reglas/README/mapas/archivo presentes y copias de plantilla eliminadas. Declara inicialización completa solo al superar todo y About aplicable. Archivo registra pasos previos a push realizados, no éxito remoto prematuro. Si push falla o resultado desconocido, conserva commits locales y progreso real, informa incompleto; recupera con registro (incluso todo candidato archivado) y estado remoto real, actualizando registros con commit nuevo normal si hace falta, sin repetir pasos completos.
- Si se pide solo local, informa finalización local y pasos remotos no ejecutados. Sin remoto o permiso, informa bloqueo salvo autorización solo local. Detente tras inicializar, espera nueva tarea funcional, no otra aprobación; no desarrolles antes de completar. Otros proyectos conservan aprobación inicial y autorización independiente de commit/push.

- Explicita el criterio de archivo: pasos locales verificados; cierre remoto demostrado por el commit de inicialización que introduce el archivo alcanzable desde la rama remota predeterminada indicada (primer push aún exige igualdad HEAD/árbol). Avances remotos posteriores normales no invalidan incorporación. No repitas push, limpieza ni About tras completar. Solo local explícito no exige comprobar dirección remota/rama predeterminada; omite operaciones remotas expresamente prohibidas e informa.

### 1.2 Revisión de reglas y recuperación del contexto

- Antes del primer desarrollo de cada sesión nueva, lee realmente AGENTS.md raíz, secciones 0–8 de RULES.md y las opcionales aplicables. No presupongas carga automática completa ni sustituyas texto original por memoria o resumen de otra sesión.
- En cada tarea nueva independiente, cambio de reglas, compactación observable de contexto, recuperación de interrupción, traspaso de sesión/agente o incertidumbre sobre las reglas disponibles, relee AGENTS.md, reglas obligatorias y pertinentes, recupera todo y progreso verificado. Incluso sin aviso de compactación, si el recuerdo es incompleto o dudoso relee antes de editar.
- En una tarea continua no releas todo por cada pensamiento, llamada de herramienta o archivo editado. Antes de ampliar alcance o modificar funciones compartidas/estructura de alto impacto, revisa originales pertinentes y riesgos; antes de aceptación, archivo y commit autorizado, contrasta reglas pertinentes con cambios reales, mapas, diseño, todo y comprobaciones necesarias. Corrige omisiones autorizadas e informa lo no verificable.
- Registra brevemente versión, secciones aplicables, restricciones clave y pruebas de aceptación en todo existente; actualiza tareas medianas/grandes en hitos verificados para recuperar. No dupliques reglas completas ni crees otro archivo de memoria redundante. Original prevalece sobre resumen; marcar una casilla o afirmar lectura no demuestra cumplimiento.

### 1.3 Actualización de reglas (independiente de la inicialización)

- Esta sección actualiza AI Coding Rules, no la inicialización ni las actualizaciones del software (sección 13). No compruebes ni actualices por red automáticamente; accede al origen solo a petición explícita de comprobación o actualización. Solo comprobar no cambia archivos.
- Origen fiable: https://github.com/TaoJinGe/AI-Coding-Rules. Obtén versiones formales de GitHub Releases; solo publicadas y no preliminares (mayor estable por defecto, o versión indicada). Resuelve etiqueta a commit exacto, verifica idioma, archivos y marcadores. Ramas candidatas solo para pruebas explícitamente autorizadas con commit exacto indicado, no versiones formales. No ejecutes scripts del origen ni instales herramientas adicionales.
- Antes de actualizar, verifica inicialización terminada y lee AGENTS.md local, docs/RULES.md y registro de incorporación para identificar versión, idioma y commit de origen anterior fiable. Prioriza commit registrado o etiqueta fiable; para v2.3 histórica sin Release, comprueba commit de origen `07f136c813c16d0a17ef11ce9ff6719d19885897`; otras versiones antiguas, consulta historia fiable. No deduzcas base solo por texto de versión, nombres o HEAD actual. Si base desconocida, versión/idioma incoherentes, inicialización pendiente o destino es origen, detén actualización automática e informa; nunca reinicialices.
- Una solicitud explícita de actualización solo autoriza edición local de AGENTS.md raíz y docs/RULES.md. Revisa árbol y cambios existentes; no sobrescribas cambios sin commit del usuario, prepares otros archivos, hagas reset, clean, force-push ni commit/push automático. Compara locales y nuevos oficiales con ambos archivos oficiales anteriores del mismo idioma como base común; sustituye solo sin diferencias personalizadas; si ambos lados cambian, fusiona a tres vías (Git o comparación equivalente por secciones).
- Conserva reglas personalizadas, valores reales de propiedades, idioma de trabajo y restricciones existentes. Si hay conflicto, semántica ambigua o cambio necesario de restricciones del usuario, muestra conflicto y propuesta; sin aprobación explícita no apliques versiones en conflicto ni adelantes marcadores. Valida ambos candidatos juntos en memoria o ubicación temporal segura antes de actualizar; si falla, revierte solo tus escrituras, no archivos del usuario.
- No reinicialices, reconstruyas mapas, modifiques código funcional, README, About, LICENSE, configuración, registro de inicialización, todo existente o diseño; no migres directorios ni crees nueva estructura excepto almacenamiento temporal. Alinear estructura o aplicar normas nuevas que exijan cambios funcionales requiere tarea aparte autorizada, no migración implícita.
- Verifica que solo cambian las dos reglas como previsto, versión/idioma/referencias/integridad coinciden y propiedades/personalizaciones se conservan. Actualiza ambos marcadores y procedencia (commit exacto, sin credenciales), conserva base anterior trazable mediante historial Git o diff revisable. Misma versión no cambia sin autorización de migración; bajar versión, mismo número con origen distinto o cambiar idioma requiere aprobación aparte. Informa versión anterior/nueva, commit, contenido conservado, conflictos, verificaciones y reversión; por defecto deja diff local, commit/push solo con autorización explícita separada.

## 2. Mapa de código (code-map)

- `docs/code-map/INDEX.md`: entrada única a directorios reales, archivos importantes e índices hijos; agrupa por áreas reales sin duplicar cobertura detallada.
- `docs/code-map/<ruta-relativa-del-directorio-fuente>/INDEX.md`: índice detallado de un directorio real, conserva jerarquía para evitar colisiones. Créalo si hay más de cinco archivos, complejidad o cambios frecuentes; no mezcles áreas ajenas.
- Cada índice (entrada, navegación intermedia y detalle) tiene máximo 300 líneas físicas. Cerca del límite, crea `INDEX.md` hijos por directorio, responsabilidad o dominio real; usa páginas como `part-01.md` si hace falta. El padre enlaza todos sus hijos directos; cada registro es localizable desde la entrada. Divide recursivamente sin límite fijo de archivos o profundidad; no leas todos los índices a la vez.
- Declara cobertura de hijos y evita duplicar registros detallados; resúmenes y enlaces del padre no son duplicación. En incorporación crea ambas entradas y registra estado vacío o ausencia de flujos sin inventar estructura.
- Cada índice general de código y índice detallado de código tiene máximo 300 líneas. Divide por cobertura y responsabilidad, no por duplicación.
- Cada entrada incluye ruta real, responsabilidad breve y concreta en lenguaje natural, posición en módulo e impacto necesario. índice general de código puede resumir; índice detallado de código enumera archivos/subdirectorios de su cobertura declarada; no todo archivo necesita índice detallado de código independiente.
- Enlaza mapas hijos. Usa formato estable analizable (p. ej., viñeta, ruta relativa entre acentos graves, responsabilidad e impacto); admite formato antiguo documentando convenciones del analizador.
- Marca FLOW_ID relacionados en archivos de acciones/API/datos/estado; no dupliques cadenas completas.
- Marca alto impacto: estilos/temas/plantillas/zonas comunes, rutas/entradas, configuración, compilación/despliegue, interfaces, lectura de credenciales e integraciones externas.
- Alta, baja, movimiento, renombrado o cambio de responsabilidad exige sincronizar mapas pertinentes. No inventes estructuras ni listes rutas sin explicación.
- Excluye dependencias, generados, temporales y otros elementos expresamente fuera de alcance según necesidad. Directorios vacíos no son módulos de negocio.
- Respeta la estructura real; no impongas carpetas de frameworks. Antes de migrar, explica motivo, archivos/compilación/despliegue afectados, índices y verificación; pide aprobación.

- Todo archivo real de código, configuración y demás archivos del proyecto en alcance que requieran navegación debe localizarse como registro concreto desde `code-map/INDEX.md`; resúmenes de directorios no sustituyen detalle exigido. Documenta exclusiones y motivos; verifica cobertura, rutas reales y acceso padre-hijo durante incorporación y cambios. Nunca indexar como código los propios índices de `docs/code-map/` o `docs/flow-map/` ni cartografiar recursivamente reglas, diseño y tareas; basta una referencia breve en la entrada.
- La IA no excluirá unilateralmente código funcional real, configuración de ejecución ni scripts necesarios. Exclusión necesaria exige autorización explícita o reglas de proyecto confirmadas; registra alcance y motivo. Conserva exclusiones legítimas de dependencias, generados y temporales; mapas no se indexan recursivamente.
- Índices padres sirven principalmente para navegar. Aun por debajo de 300 líneas, directorios con más de cinco archivos, complejos o de cambios frecuentes requieren un índice hijo detallado independiente. No mezcles módulos ajenos para reducir archivos.

### 2.1 Formato y división de registros

- índice general de código y índice detallado de código representan carpetas y archivos de su cobertura; un árbol sin explicaciones no sustituye un mapa.
- Explica categoría funcional de carpeta y responsabilidad concreta de archivo; impacto real en UI, interacción, API, estado, datos o build.
- índice general de código exige impacto por entrada; índice detallado de código lo indica según corresponda, obligatorio en archivos compartidos o de alto impacto.
- Si las áreas son grandes o complejas, divide antes de 300 líneas cuando convenga. Mantén la entrada única y añade navegación hija por áreas reales; divide detalles por subárea o responsabilidad, manteniendo acceso.
- No pongas índice general de código en raíz docs/; conserva allí reglas y entradas necesarias, mapas en directorios asignados.
- No sugieras ni crees carpetas convencionales (src/, assets/, components/) por costumbre; solo por necesidad real o tecnología existente.
- Ejemplo de formato, nunca copiar como mapas reales:

```text
índice general de código:
- `app/` — módulo de aplicación (impacto: entrada; ver docs/code-map/app/INDEX.md)
- `config/settings.ext` — carga configuración (impacto: configuración)

índice detallado de código (cubre app/):
- `app/action.ext` — entrada de operación (impacto: comportamiento; FLOW_ID: ITEM_SAVE_001)
- `app/shared/` — módulos reutilizables (impacto: consumidores)
```

- Rutas, extensiones y FLOW_ID ficticios; usa rutas y responsabilidades reales.

- Migra proyectos existentes a los nuevos directorios solo con autorización. Conserva registros válidos, cobertura y FLOW_ID (incluidos obsoletos); sincroniza enlaces, comprobadores y docs, verifica integridad antes de retirar índices antiguos. No migres automáticamente al cambiar nombres de la plantilla.

## 3. Mapa de flujos (flow-map)

- `docs/flow-map/INDEX.md`: entrada única por dominio funcional real; indica alcance, índices hijos, entradas principales e impacto alto.
- `docs/flow-map/<dominio-funcional>/INDEX.md` y archivos temáticos `.md`: cadenas reales por dominio y subdominio; cada índice tiene máximo 300 líneas.
- Usa nombres breves de dominio y anida subdominios reales según necesidad. Cada nivel usa `INDEX.md` como entrada; detalles en índice del dominio o archivos temáticos. Aplica división recursiva y límite de 300 líneas de la sección 2, sin duplicar definiciones FLOW_ID.
- Una definición estable y única de FLOW_ID por flujo (inglés mayúsculo y número, p. ej. ITEM_SAVE_001); referencias pueden repetirse, no reutilices ID obsoletos.
- Campos: FLOW_ID, nombre, entrada (página/comando/evento), disparador, archivo cliente, función/evento cliente, entrada API/servidor, archivos servidor, impacto de datos, cambios de estado, FLOW_ID relacionados, riesgo, verificación y estado. Marca no aplicable o pendiente con motivo.
- Refleja comportamiento real; planes identificados como tales. No inventes frontend/backend para proyectos sin interfaz.
- Antes de cambiar acciones, rutas, comandos, formularios, enlaces, diálogos, subida/descarga, autenticación, guardado/borrado, API, datos, estado o administración, consulta mapas y flujos relacionados, interfaces e impacto.
- Sincroniza los índices pertinentes de code-map y flow-map en cada nivel afectado afectados si cambian archivos, entradas, comportamiento, API, datos/estado, permisos, enlaces o relaciones. Confirma sin reescribir cuando un cambio local no afecta mapas.
- Cada cambio funcional exige comprobar individualmente índices generales/detallados de código y flujos y relaciones, incluso sin nuevo archivo. Sincroniza registros que cambien. Si no requieren actualización, anota brevemente FLOW_ID afectados (nuevos, obsoletos o ninguno), rutas de índices, resultado y evidencia necesaria en todo existente. No aceptes solo una afirmación de sincronización; no reescribas registros iguales ni dupliques documentos.
- Conserva flujos obsoletos con estado deprecated, FLOW_ID sustituto (o ninguno) y motivo; rutas históricas no son dependencias vigentes.
- Los mapas no sustituyen diseño de producto ni arquitectura.

- Cada dominio funcional independiente requiere índice hijo detallado. Subfunciones complejas, modificables independientemente o con entradas/dependencias distintas deben dividirse incluso por debajo de 300 líneas. La entrada solo resume dominios, entradas principales, riesgos y navegación, sin cadenas completas. Todo flujo real debe localizarse desde `flow-map/INDEX.md`; si no hay funciones, registra estado vacío.

### 3.1 Formato estándar

- Cada entrada índice general de flujos indica dominio, alcance, índice detallado de flujos, entradas principales y notas de alto impacto.
- Cada campo índice detallado de flujos en su propia línea. Explicita nivel de riesgo y acciones/resultados esperados de verificación.
- Cuando aplique, enumera tablas/objetos reales y lecturas/escrituras, describe transición de estado real. No basta “afecta base de datos” o “requiere pruebas”.
- Referencias en mapas y flujos relacionados apuntan a definiciones reales; referencias repetidas no son definiciones duplicadas.
- Solo ejemplo de esquema; marca campos no aplicables sin inventar. Conserva nombres de campo estables y analizables.

```text
FLOW_ID: ITEM_SAVE_001
Nombre: Guardar elemento
Entrada: página, comando o evento real
Disparador: acción guardar
Archivo cliente: ruta real o no aplicable
Función/evento cliente: función o evento real
Entrada API/servidor: entrada real o no aplicable
Archivos servidor: rutas reales o no aplicable
Impacto datos: objetos reales y lecturas/escrituras
Cambios estado: estado real antes/después
Flujos relacionados: FLOW_ID reales o ninguno
Nivel riesgo: según impacto real
Verificación: ejecutar y comprobar comportamiento, estado y flujos relacionados
Estado: estado real
```

- Conserva FLOW_ID original de obsoletos e indica por separado estado, sustituto (o ninguno) y motivo.
- Nuevos botones, formularios, enlaces, acciones de página u otras entradas exigen evaluar el flujo aunque no se añadan archivos.

## 4. Responsabilidad y tamaño

- Cada archivo fuente tiene responsabilidad principal cohesionada; evita funciones ajenas, acoplamiento, duplicación y efectos ocultos.
- Prefiere módulos independientes para componentes/acciones/API/estado/datos complejos o reutilizables; controles simples pueden quedar en su componente. No separes todos los botones ni prohíbas combinar UI y lógica por sistema; respeta tecnología y responsabilidades.
- Fuente editable por IA: objetivo ≤ 300 líneas físicas con comentarios y blancos; 301–500, evalúa cohesión y división; más de 500 normalmente divide por responsabilidad, salvo excepción justificada por lenguaje, framework o cohesión.
- Registra excepciones y umbrales específicos en notas técnicas/configuración; sincroniza comprobadores. No relajes silenciosamente.
- No comprimas código, borres comentarios útiles ni cortes mecánicamente. Preserva comportamiento, dependencias claras y evita ciclos. Archivos antiguos grandes no autorizan refactorización ajena.
- Generados, terceros y archivos de bloqueo excluidos; no edites manualmente generados ni terceros. Si solo hay artefacto, informa y obtiene autorización para excepción necesaria.

- Mantén en raíz solo entradas del proyecto, requisitos de tecnología/herramientas, configuración necesaria y archivos convencionales (README, LICENSE, AGENTS.md, manifiestos, locks, entradas CI). Clasifica nuevos archivos por responsabilidad real; no uses raíz como almacén temporal ni muevas rutas exigidas por herramientas solo por reducir archivos. Antes de mover existentes, revisa llamadas, compilación, ejecución, despliegue y convenciones externas; consigue autorización necesaria, sincroniza referencias/mapas y verifica. No crees directorios sin uso real.

### 4.1 Evaluación de responsabilidades

- Evalúa responsabilidad principal, funciones ajenas, necesidad de dividir e impacto en otros módulos.
- Si hay responsabilidades ajenas, evalúa división funcional/lógica; solo reestructura lo autorizado, sin reescribir módulos ajenos.
- Prefiere módulos independientes para funciones complejas nuevas; agrupa por función real. No mezcles responsabilidades ajenas por facilidad de edición.
- Tras dividir, verifica llamadas originales, comportamiento, dependencias, duplicación y efectos ocultos.

## 5. Diseño legible y comentarios

- docs/design/README.md es entrada de conocimiento; docs/design/product/README.md y docs/design/technical/README.md son navegación. Genera tras completar incorporación y según necesidades reales, sin módulos predefinidos.
- Producto: objetivos, usuarios/usos, requisitos, comportamiento, reglas, límites, decisiones/motivos, aceptación y estado. Investigación y competencia opcionales.
- Técnica: arquitectura, módulos, infraestructura reutilizable, principios, alternativas, interfaces, datos, algoritmos/fórmulas, restricciones, excepciones, riesgos y verificación pertinentes.
- Dominios independientes en carpetas con README; subdominios complejos anidados; temas independientes en archivos; detalles simples en secciones. Objetivo ≤ 300 líneas por documento, divide por tema.
- Lenguaje claro para entender por qué y cómo; enlaza diseños, rutas reales, FLOW_ID y pruebas cuando ayude; una descripción vigente y autorizada por tema.
- Distingue planificado, en desarrollo, implementado y obsoleto. Diseña cambios funcionales sustanciales antes de implementar; correcciones pequeñas solo revisan y actualizan diseños afectados.
- Sincroniza cambios de requisitos, comportamiento, rutas, decisiones o implementación. Investiga discrepancias; no legitimes errores ni sobrescribas requisitos. Historia en Git, no documentos “final/corregido” duplicados.
- Comentarios útiles junto al código: intención, contratos, parámetros/retornos y decisiones especiales. Actualízalos. Extrae referencias API/esquemas deterministas con herramientas existentes si conviene; no dupliques manualmente. Derivados reproducibles pueden ignorarse en Git con origen y generación documentados; diseños autorizados, índices y tareas se versionan.
- Nuevas sesiones leen solo documentos pertinentes.

- Diseños son conocimiento vigente, no copia de mapas. Registra decisiones funcionales/técnicas confirmadas e impactos necesarios para evitar cambios silenciosos de requisitos anteriores.
- Genera navegación y subdocumentos según necesidades reales; no precrees autenticación, pagos ni módulos concretos.

- Al inicializar, sustituye el README.md intacto de la plantilla por la presentación del proyecto real. Retira promoción, navegación de idiomas e instrucciones de la plantilla. Usa solo nombre y hechos confirmados; si faltan datos basta el título. No inventes funciones, tecnología, comandos de instalación ni estado de desarrollo. Conserva README personalizado. Sincroniza documentación pública pertinente cuando cambien funciones, uso o instalación reales; no impongas traducciones; modifica GitHub About solo con autorización de inicialización de sección 1 o autorización explícita independiente.

- Directorios dedicados solo contienen su responsabilidad y navegación/adjuntos necesarios: docs/design/product/ diseño de producto, docs/design/technical/ diseño técnico, docs/code-map/ y docs/flow-map/ sus mapas, docs/todo/ tareas reales y archivo. No mezcles documentos ajenos, código de producción, logs temporales, scripts experimentales, compilados ni respaldos duplicados. Clasifica otra documentación duradera bajo docs/ según finalidad; no precrees directorios inútiles.
- Para conservar HTML de páginas, muestras UI, prototipos interactivos, borradores y adjuntos como referencias, crea docs/design/prototypes/ cuando se necesite y organiza por tema. Marca prototipos de referencia y aísla de código, compilación, rutas y despliegue de producción; no los trates como funcionalidad implementada. Conserva prototipos útiles y procedencia, no borres recursos del usuario al terminar; implementación real en directorios funcionales.
- Scripts de depuración desechables, verificaciones temporales, logs e intermedios: usa almacenamiento temporal de herramientas o .tmp/ bajo demanda. Primero confirma aislamiento e ignorado Git (p. ej. patrón raíz /.tmp/ en .git/info/exclude local o configuración existente); por defecto sin commit, despliegue, secretos ni dependencias funcionales. Al finalizar limpia solo archivos que generaste para esta tarea y confirmaste innecesarios, y sus directorios vacíos; conserva archivos de otras tareas/usuario. Ante duda informa, sin borrado recursivo forzado. Clasifica scripts reutilizables, pruebas, configuración y evidencias por responsabilidad e indexa cuando proceda; no eludas mantenimiento mediante temporales.

## 6. todo y aceptación

- docs/todo/ para abiertos y docs/todo/completed/ para archivados; crea si faltan, sin otros subdirectorios ni tareas ficticias.
- Tarea simple: un Markdown; mediana: fases; grande: padre/hijos con ID único entre activos y archivo (001, 002-01). Enlaces relativos, sin anidación ilimitada.
- Recupera tareas, comprueba progreso, registra objetivo, pasos, dependencias y aceptación antes de cambiar. Una línea por casilla - [ ] o - [x]; simplifica tareas simples.
- Marca cada punto al completarlo y verificarlo; padre solo cuando hijos aceptados. Bloqueos sin marcar con motivo; actualiza ante cambios. No declares completado lo ficticio o no probado.
- Archiva después de verificaciones y sincronización de índices/diseño; no borres ni sobrescribas historia. Corrige enlaces y mapas, verifica archivo.
- Versiona todo con código/mapas/diseño en Git público o privado; push autorizado. Sin secretos, datos privados o detalles sensibles de vulnerabilidades no resueltas; revisa todo e historia antes de conversión pública autorizada. No cambies visibilidad por tu cuenta.
- Si commit/push no está disponible, conserva progreso local e informa.

### 6.1 Ejemplo de tarea

- Antes de cada desarrollo, edición o corrección busca tareas relacionadas; continúa la existente sin duplicar IDs/listas.
- Sigue orden y dependencias; tareas medianas en un solo archivo por fases.
- No ignores docs/todo/ ni archivo en Git; no borres historial sin autorización.
- Ejemplo de formato, no tarea predefinida:

```text
Archivo: 001-nombre-tarea.md
Objetivo: objetivo real
Aceptación: resultado verificable
- [ ] Implementar función
- [ ] Verificar comportamiento y regresiones
- [ ] Sincronizar mapas y diseño
- [ ] Completar comprobaciones necesarias
```

- Tareas grandes: 002-tarea-principal.md, 002-01-subtarea.md, IDs y enlaces relativos; no marques padre prematuramente.

### 6.2 Puntos de control y sincronización Git

- Guarda resultados verificados, no por minutos: después de cada tarea independiente aceptada o etapa reversible verificada guarda código, mapas, diseño y todo. Con autorización de commit hazlo pronto; tareas medianas/grandes tienen commits reversibles en hitos, no solo al final. Sin permiso conserva diff local, informa y solicita según necesidad; desarrollo normal no autoriza commit automáticamente.
- Prepara solo rutas autorizadas; revisa estado Git, diff, secretos y comprobaciones necesarias. No mezcles cambios del usuario/otras tareas, no hagas commit de código no verificado como terminado, reset ni force-push. Mensaje veraz, pendientes en todo, no archivo falso.
- Con permiso puntual o permanente aplicable, push normal tras cada commit válido al remoto y rama indicados. Verifica destino, relación local/remoto, protección y política de release. Sin force-push, cambio unilateral de rama por defecto ni elusión de revisión. Sin permiso conserva progreso local e informa, no bloquees tareas ajenas.
- Tras push verifica remoto contiene commit objetivo. Fallo/desconocido: conserva commit local, registra motivo y sincronización pendiente; al recuperar trabajo autorizado verifica estado y reintenta con seguridad, no dupliques push sincronizado. Informa divergencia/protección/pausa, no sobrescribas. Push, release y despliegue independientes; si 13.2 activado completa su ciclo.
- Si release ligado a push está activado, lee 13.2 antes del push; verifica autorización de release, disponibilidad de versión, preparación y releases pendientes. Si ya sabes que no puede completarse (falta permiso, pausa, prerrequisitos no disponibles), no hagas push a esa rama; conserva commit local e informa. Si bloqueo surge después, recupera según 13.2 sin reescribir remoto. Detén releases afectados por destino incorrecto o conflicto concurrente de versión.
- Si hay release ligado pendiente en la misma rama, resuélvelo o informa bloqueo antes de otro push; no acumules pushes unilateralmente. Verificación remota ordinaria exitosa puede registrarse en informe; no crees commits repetitivos para registrar éxito y provocar releases infinitos. Recupera sincronización/release pendientes desde todo existente, Git y estado remoto real.
- Verifica aceptación local separada de sincronización/release remoto. Commit autorizado puede incluir archivo de tarea aceptada, pero no declares cierre remoto sin verificar; conserva registro recuperable y no marques pasos remotos sin comprobar.

## 7. Comprobaciones y herramientas

- Prioriza herramientas deterministas; IA interpreta anomalías y semántica. Reutiliza lint, tests, compilación y comprobadores; crea scripts específicos solo si recurrentes y útiles. Sin runtime, carpeta o dependencia obligatoria.
- Según alcance: tamaño, cobertura/rutas inválidas/duplicación de mapas, definiciones FLOW_ID únicas y referencias válidas, enlaces locales, ID/archivo/casillas todo, secretos, diff, dependencias inválidas/cíclicas, sintaxis/tipos, pruebas/compilación. Secciones 9–13 según propiedades.
- Compara rutas reales con cobertura declarada; distingue resúmenes de entradas, referencias de definiciones e historia obsoleta de enlaces activos. Respeta exclusiones/excepciones. Diferencia no implica error ni obliga a restaurar/borrar.
- Comprobadores solo informan por defecto, sin correcciones o borrados automáticos, lecturas masivas por IA ni secretos en salida. Resultados breves y accionables; IA investiga, corrige código o documentos pertinentes y repite comprobación afectada.
- Prueba comprobadores nuevos/modificados con casos normales, anómalos y excluidos: altas/bajas/movimientos con y sin mapa actualizado, ID duplicado, referencia repetida válida, flujo obsoleto, archivo exento. Compara esperado/real; documenta cobertura, límites y uso; no prometas exactitud total.
- Versiona e indexa scripts, pruebas y configuración reutilizables; no regeneres. Descubre rutas dinámicamente salvo lista explícita justificada; centraliza umbrales/exclusiones. Revisa y actualiza al cambiar reglas, formato, estructura o tecnología; retira solo sin dependencias. Scripts desechables pueden eliminarse.
- Ejecuta por cambios/riesgo, no por frecuencia fija: comprobación local en hitos, necesaria al terminar y antes de commit reutilizando resultados válidos; validación completa aplicable antes de release autorizado. Solo docs: omite comprobaciones de código ajenas. Prefiere incrementales y dependencias afectadas; globales cuando necesarias, incluida línea base. Recorrer metadatos no es leer todo el código con IA.
- No sustituye aceptación, revisión humana o seguridad. Informa motivos y elementos no verificados si no puedes ejecutar comprobación requerida.

- Informa diferencias observadas y evidencia; no restaures ni borres archivos ni cambies comportamiento antes de investigar.
- Cobertura, excepciones y resultados revisables; comprobador aprobado no sustituye pruebas funcionales, excepciones razonables no autorizan reestructuración ajena.

- Al añadir archivos y en aceptación, comprueba responsabilidad de directorios, necesidad en raíz, aislamiento prototipo/producción, ignorado y limpieza segura temporal, cobertura de mapas y registro de revisión de reglas. Usa programas si aplica para rutas, referencias, diff Git e ignorado; el agente verifica semántica y evidencias no automatizables. No afirmes cumplimiento absoluto por pasar comprobaciones.

- Al mantener/actualizar reglas traza cada cláusula anterior y original aportada a nueva ubicación, registra preservada/equivalente/reforzada/debilitada/omitida/cambio intencional y motivo. No rebajes obligaciones ni elimines condiciones, valores por defecto, excepciones o límites de permiso por compresión/traducción; cambios semánticos requieren aprobación explícita del mantenedor. Verifica cláusulas de cinco idiomas, trazabilidad, diff y pruebas aplicables antes de release; registro puede quedar en PR de origen, no archivos extra obligatorios en derivados.
- Verifica reglas aplicables de tamaño y responsabilidad de sección 4, evidencia de sincronización y resultados reales de commit/push/release autorizados. Cumplimiento integral comprueba toda fuente editable del alcance autorizado; planes, casillas y declaraciones no sustituyen resultados.

## 8. Límites e informe

- No reescribas páginas, introduzcas frameworks/dependencias grandes, migres carpetas, borres compatibilidad, alteres selectores/campos/API, zonas comunes, SEO/analítica/anuncios, propiedades, generados o terceros sin autorización necesaria; explica motivo, impacto y validación.
- No incrustes credenciales, claves, tokens ni contraseñas; no expongas endpoints privados/producción sensibles, debug, saldos/precios sensibles, ID de tareas o URL privadas temporales en frontend público, docs o commits. Configuración segura y control de acceso; sin secretos en logs.
- Alto impacto: estilos/plantillas comunes, interfaces, rutas, permisos, datos y compilación/despliegue. Protege comportamiento ajeno al alcance; evita complicar.
- Informa archivos y motivo, impacto común/visual/interacción, API/datos/SEO/build aplicables, sincronización de índices pertinentes de code-map y flow-map en cada nivel afectado/diseño, todo/archivo, excepciones de tamaño y responsabilidades, comprobaciones reales/riesgos, propiedades y commit/push. No inventes resultados.
- Sin autorización no publiques formalmente, hagas push, limpieza destructiva ni cambios de visibilidad.

### 8.1 Lista del informe final

Indica cada resultado o no aplicable; “todo hecho” no sustituye aceptación.

- Archivos cambiados y motivo de cada cambio.
- Impacto en estilos o zonas comunes.
- Cambios visuales, móviles o de interacción.
- Cambios API, datos, permisos, SEO, build o despliegue.
- Sincronización índice general de código, índice detallado de código, índice general de flujos, índice detallado de flujos y diseño.
- Responsabilidad, tamaño y excepciones justificadas.
- Comprobaciones ejecutadas, resultados y motivos de las no ejecutadas.
- todo completado, verificado y archivado.
- Propiedades y reglas opcionales aplicables.
- Riesgos restantes, revisión manual y estado commit/push.

## 9. Frontend y zonas comunes (si aplica)

- Identifica fuente, plantilla/estilo/script común o privado y generado. Temas, layout, navegación, cabecera/pie/lateral, diálogos, formularios, subida, historial, API, selector de idioma, tarjetas y botones reutilizables tienen impacto amplio; marca páginas afectadas.
- Prefiere estilo privado para cambios locales; común solo para reutilización semántica. No contamines estilos comunes; comprueba dependencias de selectores.
- Sin aprobación no alteres jerarquía DOM común, class/id/data-*, nombres de campos, significado/destino de botones, compatibilidad ni contenido privado en plantilla común.
- Conserva estilo, móvil, diálogos, subida, historial, configuración API, campos/parámetros/rutas de envío, navegación y coherencia entre idiomas; verifica variantes afectadas.
- Pestaña nueva solo en áreas activadas que necesitan preservar página anterior. Navegación normal, login/registro, anclas, tabs, diálogos y flujos continuos mantienen comportamiento. Usa noopener, conserva destinos e idiomas; no es técnica SEO.

- Antes de editar estilos comunes evalúa varias páginas, móvil e interacciones compartidas; verifica primero si bastan estilos privados.
- índice detallado de código debe identificar páginas o áreas controladas por cada zona común.
- Para nueva pestaña usa, cuando proceda, `<a target="_blank" rel="noopener">` o `window.open(url, '_blank', 'noopener')`; verifica comportamiento según tecnología.

## 10. SEO (si activado)

- Contenido público indexable: title, description, H1 semántico, canonical, hreflang si variantes, sitemap, robots y datos estructurados pertinentes. Verifica acceso, rastreo, enlaces y alcance.
- Sistemas internos, áreas autenticadas, UI de software y API normalmente sin SEO; no añadas configuración especial fuera del objetivo; títulos, semántica, accesibilidad y seguridad normales siguen aplicando.
- Páginas públicas no indexables: noindex según necesidad; datos privados con autenticación/control de acceso. robots/noindex no son seguridad.
- No alteres campos SEO, estrategia, analítica/anuncios sin autorización. Explica páginas, presentación de búsqueda y verificación; automatiza URL/metadatos cuando convenga.

- SEO solo en áreas activadas; verifica proyectos mixtos por área, sin aplicar reglas de áreas autenticadas al contenido público.

## 11. Backend, compilación e interfaces (si aplica)

- Distingue administración local, compilador, frontend y backend real; separa responsabilidades ajenas de compilación/UI/API/configuración/datos/terceros, sin imponer capas.
- Aplica sección 4; protege contratos, datos/estado y permisos. Verifica rutas/parámetros/respuestas, migraciones y build; no expongas datos sensibles.
- Usa fuentes y procesos reales; no edites dependencias o generados por defecto.

- Verifica dependencias reales de configuración, build, preview y despliegue; no migres código solo para adaptar estructura de framework.
- No codifiques saldos, precios, IDs de tareas, URL temporales de imágenes, credenciales u otros valores reales de ejecución/sensibles en contenido público o commits; usa origen adecuado.

## 12. README público multilingüe (si activado)

- README público independiente del idioma interno. Si localización activada, cinco idiomas completos por defecto: README.md (chino simplificado base), README.en.md, README.zh-TW.md, README.es.md, README.ja.md. Respeta otros idiomas/base explícitamente acordados, sin duplicar base; conserva convenciones e idiomas confirmados.
- Orden y enlaces relativos coherentes, idioma actual marcado; sincroniza funciones, instalación, uso, configuración y seguridad; comprueba enlaces/traducciones. No alteres UI por traducir README.
- AI Coding Rules origen mantiene siempre cinco traducciones completas. Derivados siguen cinco idiomas por defecto o alcance acordado solo si localización activada; si no, no se exige.

- Para la convención de cinco idiomas de la plantilla: 简体中文 · English · 繁體中文 · Español · 日本語; otros proyectos adaptan según idiomas acordados.
- Centra navegación arriba de cada versión; idioma actual en negrita, otros con enlaces relativos clicables; todas las versiones se interconectan.
- Actualiza primero la base acordada y luego traducciones activadas; en discrepancias manda la base.

## 13. Release y actualización (si activado y autorizado)

- Releases formales de software usan SemVer y tags vX.Y.Z. Con permiso puntual o permanente válido, GitHub Actions por defecto prueba, compila, empaqueta, verifica y publica instaladores. Commit normal no es release ni permiso adicional; sigue política autorizada 13.2.
- Si CI sin cuota/servicio, intenta automáticamente entornos equivalentes disponibles nativos locales, Docker u otros, con mismos estándares de pruebas/compilación/empaquetado/verificación. Tras validación local sube artefactos a GitHub Releases según autorización; si imposible informa bloqueo, no bajes estándares ni inventes éxito. Tags formales solo con release autorizado.
- Solo SO/CPU compatibles; instaladores en Release Assets, no historial fuente. Notas: novedades, correcciones, mejoras, descargas, instalación, actualización, seguridad; enlaces directos reales por SO/arquitectura/formato instalador/portable y versión recomendada si aplica.
- Si notas multilingües activadas, prepara traducciones docs/releases/vX.Y.Z/ antes del tag; enlaza mismo tag y release oficial, sin JS ni selector nativo inexistente.
- Genera/sube SHA256SUMS.txt; verifica versión, tag, nombres, sumas, enlaces y pruebas/build/release reales. Protege claves de firma/tokens, visibilidad, autorización de descargas privadas, permisos/costes CI; no incrustes tokens privados en cliente.
- Actualización automática activada: tecnología y origen confiables, verifica firma/integridad, distingue firma de paquete y del SO, conserva versión anterior ante fallo y protege datos/configuración/credenciales. No inventes estado de firma.
- Web, servidor, bibliotecas y proyectos sin instaladores/actualizaciones omiten cláusulas no aplicables.

### 13.1 Notas y aceptación de descargas

- Con instaladores activados y release autorizado, GitHub Actions por defecto; si falla cuota/servicio intenta build local equivalente disponible, sin abandonar ni bajar estándares.
- Localización de notas activada: chino simplificado y otros cuatro idiomas por defecto; navegación superior igual a README. Si base/idiomas acordados distintos, sincronízalos. Prepara y versiona traducciones antes del tag y verifica enlaces al mismo tag.
- Clasifica archivos reales: Windows por arquitectura e instalador/portable; macOS Universal, Apple Silicon, Intel según soporte; Linux por arquitectura/formato soportado.
- Con artefactos descargables, marca claramente versiones comunes/recomendadas; enlaces directos a adjuntos reales actuales, no solo Assets. Sin recomendación posible, indícalo.
- No inventes plataformas, instaladores, enlaces, firmas ni pruebas.
- Usa fuente confiable de actualización (normalmente GitHub Releases para proyectos GitHub); conserva versión anterior ante fallo y protege datos, configuración y credenciales.

### 13.2 Autorización de release, incrementos y publicación ligada a push

- Release manual por defecto. Publicar tras cada push a rama de release solo con activación explícita del usuario y autorización aplicable. Normalmente main; registra rama real. Permiso permanente limitado a repositorio/rama/operaciones/condiciones explícitos, revocable, no autoriza push. Sin enlace, sigue tareas de release autorizadas.
- Si política activada, cada push autorizado a rama indicada (arreglos, UI, nuevas funciones, etc.) requiere release formal inmediato tras aceptación; no termines normalmente con código subido y versión antigua. Antes de push decide versión/plan, prepara archivos de versión y notas localizadas aplicables. Tras push verifica commit y CI nube (local equivalente si no disponible), etiqueta, publica y valida según autorización; no declares éxito antes. Sin instaladores publica versión real de código/docs aplicable sin inventar adjuntos.
- Desde mayor versión estable realmente publicada y todos los cambios, incrementa SemVer: correcciones compatibles/ajustes UI u optimización sin función nueva incrementan Z; nuevas funciones visibles compatibles incrementan Y y reinician Z; API incompatible o cambios mayores incompatibles incrementan X y reinician Y/Z. Cambios mixtos toman nivel mayor, no reutilices/sobrescribas versiones. Permiso permanente cubre patch/minor sin confirmar repetidamente; major, cambios incompatibles (migración de datos, protocolos, eliminación), permiso dudoso o pausa requieren confirmar. Plantilla de reglas puede conservar tags vX.Y, no impongas normas de instalador a docs.
- Reporta versión real, commit etiquetado, enlace de release, adjuntos/SHA256 aplicables, CI o validación local equivalente, estado real de firma y verificación remota. Sin clave indica sin firma; no eludas verificación exigida ni inventes firma. Fallo/red/resultado desconocido: informa 'push realizado, release bloqueado' si aplica, commit/versión/motivo, registra pendiente en todo existente. Al recuperar trabajo autorizado verifica tag, Release y artefactos y completa si aún autorizado; sin duplicar ni mover tags publicados. Detén ante revocación o cambios remotos desconocidos.
