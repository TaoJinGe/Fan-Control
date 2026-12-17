<h1 align="center">AI Coding Rules</h1>

<p align="center">
  <a href="README.md">简体中文</a> · <a href="README.en.md">English</a> · <a href="README.zh-TW.md">繁體中文</a> · <strong>Español</strong> · <a href="README.ja.md">日本語</a>
</p>

<p align="center"><strong>Menos desvíos para la IA, más control sobre el desarrollo</strong></p>

<p align="center">
  <a href="https://github.com/TaoJinGe/AI-Coding-Rules/releases"><code>v2.5</code></a> &nbsp;
  <a href="LICENSE"><code>MIT License</code></a> &nbsp;
  <code>AI Coding</code> &nbsp;
  <code>Vibe Coding</code> &nbsp;
  <code>GitHub Template</code>
</p>

---

v2.5 conserva tamaño adaptable, modularidad y lectura acotada. Añade hitos verificados, autorizaciones separadas de commit/push/release, publicación opcional ligada a push, incrementos de versión y recuperación, y refuerza verificación de mapas. Sin permiso por defecto de commit/push/release; actualización solo dos archivos de reglas.

## Empieza aquí

Una plantilla gratuita de GitHub para agentes de programación con IA. Crea tu propio proyecto con navegación precisa, conocimiento persistente y cambios verificados. No requiere instalar software.

1. En la página GitHub de este repositorio, pulsa **Use this template → Create a new repository**.
2. Escribe el nombre de tu proyecto, elige público o privado y créalo. Es un repositorio independiente, no un fork.
3. Obtén la URL con **Code** en tu nuevo repositorio, clónalo y abre el proyecto con tu herramienta de IA.
4. Envía esta instrucción a un agente con acceso de lectura y escritura:

```text
Lee AGENTS.md e inicializa este proyecto en español.
```

El agente instala reglas elegidas, elimina copias intactas y directorios de idioma vacíos, crea mapas reales, convierte README, configura descripción GitHub aplicable, archiva incorporación, hace commit y push a tu repositorio, verifica coincidencia remota/local, informa y se detiene. La instrucción autoriza solo esos pasos sin otra aprobación, no push de desarrollo posterior ni releases. Informa bloqueos de permisos o límites del usuario. GitHub no ejecuta inicialización; la instrucción anterior también sirve si la herramienta no lee AGENTS.md automáticamente.

Durante la inicialización, el agente sustituye el README.md intacto de la plantilla por la presentación de tu proyecto, solo con hechos confirmados; conserva un README personalizado.

## Actualizar un proyecto inicializado

Actualizar reglas es independiente de inicializar y no reconstruye el proyecto. Sin comprobación de red ni actualización automática por defecto. Consulta [Releases](https://github.com/TaoJinGe/AI-Coding-Rules/releases) para versiones formales, notas o suscribirte a avisos.

```text
Comprueba la última versión formal de AI Coding Rules (https://github.com/TaoJinGe/AI-Coding-Rules/releases). Si hay nueva versión, lee su procedimiento de actualización en mi idioma y fusiona de forma segura AGENTS.md y docs/RULES.md del proyecto conservando todas las propiedades y personalizaciones. No reinicialices, edites otros archivos ni hagas commit/push automático; informa conflictos primero.
```

Proyectos con versiones anteriores pueden usar la instrucción. Solo comprobar no cambia archivos; verifica base anterior fiable y commit de la nueva etiqueta formal antes de actualizar, informa conflictos. Usuarios nuevos inicializan como arriba sin instalar Skill ni herramientas extra.

## ¿Por qué usarlo?

- Reduce lecturas innecesarias y contexto mediante índices.
- Protege funciones existentes rastreando dependencias antes de cambiar.
- Conserva decisiones y tareas entre sesiones y agentes.
- Delega comprobaciones deterministas a herramientas y anomalías a la IA.

## Cómo funciona

- **Rules** (`RULES.md`) — ¿Qué reglas debe seguir la IA?
- **code-map** — ¿Dónde está el código y qué hace?
- **flow-map** — ¿Qué funciones y dependencias afecta el cambio?
- **design/product** — ¿Qué hacer y por qué?
- **design/technical** — ¿Cómo y por qué se implementa?
- **todo** — ¿Qué falta y qué se verificó?
- **Comprobaciones** — ¿Son coherentes reglas mecánicas y referencias?

Reglas → mapas/diseño pertinentes → impacto → todo → implementación y pruebas → sincronización → comprobaciones → archivo.

## Estructura tras inicializar

```text
AGENTS.md
README.md
LICENSE
docs/
├── RULES.md
├── code-map/
│   └── INDEX.md
├── flow-map/
│   └── INDEX.md
├── todo/
│   └── completed/
└── design/
    ├── product/
    └── technical/
```

Ambos mapas empiezan en `INDEX.md`; el agente crea índices hijos según directorios y dominios reales, máximo 300 líneas por archivo y división recursiva sin límite fijo. Lee solo índices pertinentes.

La plantilla incluye cinco paquetes de reglas en languages/ y cinco README. Solo se instala el idioma elegido en AGENTS.md y docs/RULES.md; las demás copias no modificadas se limpian una vez. La plantilla solo incluye marcadores en mapas, todo y diseño; la inicialización crea las entradas; módulos reales según necesidades. El README público y la interfaz pueden localizarse independientemente.

Crea `docs/design/prototypes/` cuando necesites prototipos de páginas; usa temporales de herramientas o `.tmp/` para desechables y limpia de forma segura. Separa código de producción de referencias y conserva solo archivos raíz necesarios. Revisa reglas en nuevas tareas, compactación y recuperación sin releer mecánicamente toda una tarea continua.

## Compatibilidad y límites

Independiente de la tecnología: web, escritorio, móvil, backend, bibliotecas, CLI y proyectos mantenidos. Para agentes con acceso a archivos (Codex, Cursor, Claude Code; pide leer AGENTS.md cuando sea necesario). Sin runtime ni scripts obligatorios: reutiliza herramientas y crea comprobaciones recurrentes solo si aportan valor. Las reglas orientan, no garantizan cumplimiento, menor uso de tokens ni ausencia de errores. Los demos pequeños pueden simplificar el flujo.

[Leer las reglas completas en español](languages/es/RULES.md)

## Licencia

[MIT](LICENSE)
