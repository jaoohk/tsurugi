//! The command tree (`cli/src/commands/commands.ts`), declared as data so the Effect-CLI
//! compatible parser (`parse.rs`) and help renderer (`help.rs`) can walk it.

/// Value primitive of a flag or argument (`effect/cli` `Primitive`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Prim {
    Bool,
    Str,
    /// `Flag.Int`, optionally checked (`Schema.Int.check(...)`).
    Int(IntCheck),
    Choice(&'static [&'static str]),
    /// `Flag.KeyValuePair` — collected into one record.
    KeyValue,
    /// `Flag.String` + `Schema.NonEmptyString`.
    NonEmpty,
    /// `serverURLFlag`: `pair --url` and `machine add --url` (`Flag.mapTryCatch(parseServerURL)`).
    ServerUrl,
    /// The global `--server` (`Flag.mapTryCatch(inferServerURL)`, 2.4.6): a bare host gets a scheme.
    ServerHost,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IntCheck {
    None,
    Min(i64),
    Between(i64, i64),
}

/// How many values a flag yields (`Flag.withDefault`, `Flag.optional`, `Flag.atMost`, ...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Arity {
    /// Boolean with default false / string with default.
    Default(&'static str),
    Optional,
    /// `Flag.atMost(n)` (`max`) / `Flag.atLeast(0)`: every occurrence.
    Many { max: Option<usize> },
}

#[derive(Debug, Clone)]
pub struct FlagDef {
    /// Input key (TS property name).
    pub key: &'static str,
    pub name: &'static str,
    pub alias: Option<&'static str>,
    pub description: Option<&'static str>,
    pub prim: Prim,
    pub arity: Arity,
    pub hidden: bool,
    /// Help metavar overriding the type name (`Flag.withMetavar`).
    pub metavar: Option<&'static str>,
    /// The raw value of a bare flag (`Flag.withOptionalValue`): the flag never takes the next argument, only an
    /// attached `=value`, and help shows its type as `[=metavar]`.
    pub optional_value: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArgMode {
    Required,
    Optional,
    Variadic { min: usize, max: Option<usize> },
}

#[derive(Debug, Clone)]
pub struct ArgDef {
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub prim: Prim,
    pub mode: ArgMode,
}

#[derive(Debug, Clone)]
pub enum Param {
    Flag(FlagDef),
    Arg(ArgDef),
}

#[derive(Debug, Clone)]
pub struct Cmd {
    pub name: &'static str,
    pub alias: Option<&'static str>,
    pub description: &'static str,
    pub params: Vec<Param>,
    pub subcommands: Vec<Cmd>,
    /// Whether a handler is registered (`$` for groups).
    pub handler: bool,
    /// `Command.withGlobalFlags`: settings accepted anywhere on this command and its descendants.
    pub globals: Vec<FlagDef>,
    /// `Command.unlisted` (`hidden` in `Spec.make`): still parses, but stays out of its parent's help,
    /// completions, typo suggestions and wizard.
    pub hidden: bool,
}

impl Cmd {
    pub fn flags(&self) -> impl Iterator<Item = &FlagDef> {
        self.params.iter().filter_map(|p| match p {
            Param::Flag(f) => Some(f),
            _ => None,
        })
    }
    pub fn args(&self) -> impl Iterator<Item = &ArgDef> {
        self.params.iter().filter_map(|p| match p {
            Param::Arg(a) => Some(a),
            _ => None,
        })
    }
    pub fn find(&self, name: &str) -> Option<&Cmd> {
        self.subcommands.iter().find(|c| c.name == name || c.alias == Some(name))
    }
    /// The subcommands help, completions, typo suggestions and the wizard show.
    pub fn listed(&self) -> impl Iterator<Item = &Cmd> {
        self.subcommands.iter().filter(|c| !c.hidden)
    }
    fn globals(mut self, g: Vec<FlagDef>) -> Cmd {
        self.globals = g;
        self
    }
    fn hidden(mut self) -> Cmd {
        self.hidden = true;
        self
    }
}

// ---------------------------------------------------------------------------------------------
// builders

fn flag(key: &'static str, name: &'static str, prim: Prim, arity: Arity) -> FlagDef {
    FlagDef { key, name, alias: None, description: None, prim, arity, hidden: false, metavar: None, optional_value: None }
}

impl FlagDef {
    fn alias(mut self, a: &'static str) -> Self {
        self.alias = Some(a);
        self
    }
    fn desc(mut self, d: &'static str) -> Self {
        self.description = Some(d);
        self
    }
    fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }
    pub fn metavar(mut self, m: &'static str) -> Self {
        self.metavar = Some(m);
        self
    }
    fn p(self) -> Param {
        Param::Flag(self)
    }
}

/// `CliFlag.optionalValue(name, metavar)` (`cli/src/framework/flag.ts`): `--name` and `--name=` give `true`,
/// `--name=value` the value; like git's `--color[=when]`, the next argument is never consumed.
fn optional_value(key: &'static str, name: &'static str, metavar: &'static str) -> FlagDef {
    let mut f = flag(key, name, Prim::Str, Arity::Optional).metavar(metavar);
    f.optional_value = Some("");
    f
}

fn boolean(key: &'static str, name: &'static str) -> FlagDef {
    flag(key, name, Prim::Bool, Arity::Default("false"))
}
fn string(key: &'static str, name: &'static str) -> FlagDef {
    flag(key, name, Prim::Str, Arity::Optional)
}
fn arg(key: &'static str, name: &'static str, description: &'static str, mode: ArgMode) -> Param {
    Param::Arg(ArgDef { key, name, description, prim: Prim::Str, mode })
}

fn cmd(name: &'static str, description: &'static str, params: Vec<Param>) -> Cmd {
    Cmd { name, alias: None, description, params, subcommands: vec![], handler: true, globals: vec![], hidden: false }
}
fn group(name: &'static str, description: &'static str, subcommands: Vec<Cmd>) -> Cmd {
    Cmd { name, alias: None, description, params: vec![], subcommands, handler: false, globals: vec![], hidden: false }
}

/// `Standalone` (`GlobalFlag.Setting("standalone")`).
pub fn standalone_flag() -> FlagDef {
    boolean("standalone", "standalone").desc("Executa com um servidor privado em vez do serviço em segundo plano")
}

/// `Server` (`GlobalFlag.Setting("server")`).
pub fn server_flag() -> FlagDef {
    flag("server", "server", Prim::ServerHost, Arity::Optional).desc("Conecta a uma URL de servidor em vez do serviço em segundo plano")
}

/// `ServerFlags`: the server settings, accepted anywhere in the commands that declare them (2.2).
fn server_flags() -> Vec<FlagDef> {
    vec![standalone_flag(), server_flag()]
}

/// `ServerParams`: the root (default TUI) keeps them as its own flags.
fn server_params() -> Vec<Param> {
    server_flags().into_iter().map(FlagDef::p).collect()
}

/// `serverURLFlag(description)`: `--url`, an HTTP(S) server URL without credentials, query or fragment.
fn server_url_flag(description: &'static str) -> Param {
    flag("url", "url", Prim::ServerUrl, Arity::Optional).desc(description).p()
}

fn permission_params() -> Vec<Param> {
    vec![
        boolean("auto", "auto").desc("Aprova automaticamente permissões não negadas explicitamente").p(),
        boolean("yolo", "yolo").hidden().p(),
        boolean("dangerouslySkipPermissions", "dangerously-skip-permissions").hidden().p(),
    ]
}

/// `LoginParams`: `auth login` and the hidden top-level `login` shortcut.
fn login_params() -> Vec<Param> {
    vec![
        arg("target", "target", "Integration ID, name, or well-known provider URL", ArgMode::Optional),
        string("method", "method").desc("ID do método de autenticação").p(),
        flag("answer", "answer", Prim::Str, Arity::Many { max: Some(100) })
            .desc("Resposta do formulário do provedor (chave=valor; repita para vários campos)")
            .p(),
    ]
}

fn with(mut a: Vec<Param>, b: Vec<Param>) -> Vec<Param> {
    a.extend(b);
    a
}

/// The executable's own name (`OPENCODE_CLI_NAME` build constant upstream).
pub const CLI_NAME: &str = "tsurugi";

/// tsurugi's own `upgrade` texts (upstream upgrades through an install method; tsurugi installs its GitHub releases).
pub const UPGRADE_DESCRIPTION: &str = "Atualiza o tsurugi para a release mais recente no GitHub, ou para a versão indicada";
pub const METHOD_DESCRIPTION: &str = "Ignorado: o tsurugi instala somente das releases do GitHub";
pub const YES_DESCRIPTION: &str = "Substitui um build local sem perguntar (obrigatório sem terminal interativo)";

pub const UPDATER_METHODS: &[&str] = &["curl", "npm", "pnpm", "bun", "yarn", "vp", "brew", "winget"];
pub const PATH_NAMES: &[&str] = &["db", "home", "data", "config", "cache", "state", "tmp", "bin", "log", "repos"];

/// Global flags (`GlobalFlag.BuiltIns` + the app's `--print-logs`), in help order.
pub fn global_flags() -> Vec<FlagDef> {
    vec![
        boolean("help", "help").alias("h").desc("Mostra informações de ajuda"),
        boolean("version", "version").alias("v").desc("Mostra informações de versão"),
        boolean("wizard", "wizard").desc("Inicia o modo assistente para um comando"),
        flag("completions", "completions", Prim::Choice(&["bash", "zsh", "fish", "powershell", "sh", "pwsh"]), Arity::Optional)
            .metavar("<bash|zsh|fish|powershell|sh|pwsh>")
            .desc("Imprime o script de completamento do shell"),
        flag(
            "logLevel",
            "log-level",
            Prim::Choice(&["all", "trace", "debug", "info", "warn", "warning", "error", "fatal", "none"]),
            Arity::Optional,
        )
        .desc("Define o nível mínimo de log")
        .metavar("<all|trace|debug|info|warn|warning|error|fatal|none>"),
        boolean("printLogs", "print-logs").desc("Imprime logs no stderr (logs do servidor exigem --standalone)"),
    ]
}

/// The full command tree.
pub fn root() -> Cmd {
    let continue_flag = || boolean("continue", "continue").alias("c").desc("Continua a última sessão").p();
    let session_flag =
        || string("session", "session").alias("s").desc("ID da sessão a continuar, ou a criar se não existir").p();
    let mut root = cmd(
        CLI_NAME,
        "tsurugi — agente de codificação no terminal (compatível com opencode)",
        with(
            with(server_params(), permission_params()),
            vec![
                arg("directory", "directory", "Diretório onde iniciar o Tsurugi", ArgMode::Optional),
                continue_flag(),
                session_flag(),
                string("prompt", "prompt").alias("p").desc("Prompt a usar").p(),
            ],
        ),
    );
    let mut upgrade = cmd(
        "upgrade",
        UPGRADE_DESCRIPTION,
        vec![
            arg("target", "target", "Version to upgrade to (with or without a leading v)", ArgMode::Optional),
            flag("method", "method", Prim::Choice(UPDATER_METHODS), Arity::Optional)
                .alias("m")
                .desc(METHOD_DESCRIPTION)
                .p(),
            boolean("yes", "yes").alias("y").desc(YES_DESCRIPTION).p(),
        ],
    );
    upgrade.alias = Some("update");
    let paths_arg = Param::Arg(ArgDef {
        key: "name",
        name: "name",
        description: "Print only one path: db, home, data, config, cache, state, tmp, bin, log, repos",
        prim: Prim::Choice(PATH_NAMES),
        mode: ArgMode::Optional,
    });
    let format = |choices: &'static [&'static str], default: &'static str| {
        flag("format", "format", Prim::Choice(choices), Arity::Default(default)).desc("Formato de saída").p()
    };
    root.subcommands = vec![
        upgrade,
        cmd(
            "uninstall",
            "Desinstala o tsurugi, mantendo dados de sessão, configuração e estado",
            vec![
                boolean("dryRun", "dry-run").desc("Mostra o que seria removido, sem remover").p(),
                boolean("force", "force").alias("f").desc("Pula as confirmações").p(),
            ],
        ),
        cmd("acp", "Inicia um servidor Agent Client Protocol", vec![
            boolean("login", "login").desc("Executa o login de autenticação em vez de iniciar o servidor").p(),
        ]),
        cmd(
            "api",
            "Faz uma requisição ao servidor em execução",
            vec![
                arg(
                    "request",
                    "operation | method path",
                    "OpenAPI operation ID, or an HTTP method followed by a path",
                    ArgMode::Variadic { min: 1, max: Some(2) },
                ),
                string("data", "data").alias("d").desc("Corpo da requisição").p(),
                flag("header", "header", Prim::Str, Arity::Many { max: Some(100) }).alias("H").desc("Cabeçalho da requisição no formato nome:valor").p(),
                flag("param", "param", Prim::KeyValue, Arity::Optional).desc("Caminho OpenAPI ou parâmetro de consulta").p(),
            ],
        )
        .globals(server_flags()),
        group(
            "debug",
            "Ferramentas de depuração e diagnóstico",
            vec![
                cmd("agents", "Lista todos os agentes", vec![]).globals(server_flags()),
                cmd("config", "Lista as fontes de configuração", vec![]).globals(server_flags()),
                cmd(
                    "heap-dump",
                    "Grava um snapshot de heap do servidor em execução e imprime o caminho",
                    vec![
                        string("directory", "directory")
                            .desc("Diretório onde escrever o snapshot em vez do diretório de log do servidor")
                            .p(),
                    ],
                )
                .globals(vec![server_flag()]),
                cmd("paths", "Mostra os caminhos globais (dados, configuração, cache, estado)", vec![paths_arg]),
            ],
        ),
        group(
            "auth",
            "gerencia integrações e credenciais",
            vec![
                cmd("list", "lista integrações e credenciais", vec![format(&["default", "json"], "default")]),
                cmd("login", "conecta uma integração", login_params()),
                cmd(
                    "logout",
                    "sai da conta salva",
                    with(
                        vec![],
                        vec![
                            arg("target", "target", "Integration ID or name", ArgMode::Optional),
                            arg(
                                "credential",
                                "credential",
                                "Credential ID or label (opens an account picker when omitted)",
                                ArgMode::Optional,
                            ),
                        ],
                    ),
                ),
                cmd(
                    "export",
                    "imprime as credenciais armazenadas, incluindo segredos, como JSON",
                    with(
                        vec![],
                        vec![arg(
                            "target",
                            "target",
                            "Integration ID or name (exports every integration when omitted)",
                            ArgMode::Optional,
                        )],
                    ),
                ),
                cmd(
                    "import",
                    "importa credenciais exportadas pelo auth export",
                    with(
                        vec![],
                        vec![arg("file", "file", "JSON file to import (reads stdin when omitted)", ArgMode::Optional)],
                    ),
                ),
                cmd(
                    "switch",
                    "troca a conta ativa de uma integração",
                    with(
                        vec![],
                        vec![
                            arg("target", "target", "Integration ID or name", ArgMode::Optional),
                            arg(
                                "credential",
                                "credential",
                                "Credential ID or label (opens an account picker when omitted)",
                                ArgMode::Optional,
                            ),
                        ],
                    ),
                ),
            ],
        )
        .globals(server_flags()),
        cmd("login", "Conecta uma integração (alias de auth login)", login_params()).hidden().globals(server_flags()),
        group(
            "mcp",
            "Gerencia servidores MCP (Model Context Protocol)",
            vec![
                cmd("list", "Lista os servidores MCP configurados e seu status", vec![]).globals(server_flags()),
                cmd(
                    "add",
                    "Adiciona um servidor MCP à sua configuração",
                    vec![
                        arg("name", "name", "Name of the MCP server", ArgMode::Required),
                        arg(
                            "command",
                            "command",
                            "Command and arguments for a local server, passed after --",
                            ArgMode::Variadic { min: 0, max: None },
                        ),
                        string("url", "url").desc("URL de um servidor MCP remoto").p(),
                        flag("header", "header", Prim::KeyValue, Arity::Optional)
                            .desc("Cabeçalho HTTP para um servidor remoto, no formato nome=valor")
                            .p(),
                        flag("env", "env", Prim::KeyValue, Arity::Optional)
                            .desc("Variável de ambiente para um servidor local, no formato nome=valor")
                            .p(),
                        boolean("global", "global").desc("Escreve na configuração global em vez da do projeto").p(),
                    ],
                ),
                cmd("auth", "Autentica num servidor MCP remoto com OAuth", vec![arg(
                    "name",
                    "name",
                    "Name of the MCP server",
                    ArgMode::Optional,
                )]).globals(server_flags()),
                cmd("logout", "Remove as credenciais OAuth armazenadas de um servidor MCP", vec![arg(
                    "name",
                    "name",
                    "Name of the MCP server",
                    ArgMode::Required,
                )]).globals(server_flags()),
            ],
        ),
        group(
            "plugin",
            "Gerencia plugins",
            vec![
                cmd("list", "Lista plugins", vec![boolean("builtin", "builtin").desc("Inclui plugins de servidor embutidos").p()])
                    .globals(server_flags()),
                cmd("add", "Instala um plugin e o adiciona à configuração global", vec![arg(
                    "package",
                    "package",
                    "npm registry or Git package specifier",
                    ArgMode::Required,
                )]),
                cmd("check", "Verifica atualizações dos plugins de pacote", vec![arg(
                    "target",
                    "target",
                    "Configured package target",
                    ArgMode::Optional,
                )]).globals(server_flags()),
                cmd("update", "Atualiza os plugins de pacote", vec![arg(
                    "target",
                    "target",
                    "Configured package target; omit to update all outdated plugins",
                    ArgMode::Optional,
                )]).globals(server_flags()),
                cmd("remove", "Remove um plugin da configuração global", vec![arg(
                    "package",
                    "package",
                    "configured package specifier",
                    ArgMode::Required,
                )]),
            ],
        ),
        cmd("models", "Lista todos os modelos disponíveis", vec![]).globals(server_flags()),
        cmd(
            "stats",
            "Mostra estatísticas de uso para compartilhar",
            with(
                vec![],
                vec![
                    flag("days", "days", Prim::Int(IntCheck::Min(0)), Arity::Optional).desc("Mostra os últimos N dias; 0 significa hoje").p(),
                    flag("year", "year", Prim::Int(IntCheck::Between(1970, 9999)), Arity::Optional).desc("Mostra o ano no calendário").p(),
                    boolean("all", "all").desc("Mostra estatísticas de uso (todo o período)").p(),
                    string("project", "project").desc("Filter by project ID, or use \".\" for the current project").p(),
                    boolean("models", "models").desc("Mostra o uso por modelo").p(),
                    boolean("tools", "tools").desc("Mostra a confiabilidade das ferramentas").p(),
                    boolean("cost", "cost").desc("Mostra detalhes de custo e tokens").p(),
                    boolean("full", "full").desc("Mostra todas as seções detalhadas").p(),
                    flag("limit", "limit", Prim::Int(IntCheck::Min(1)), Arity::Default("5"))
                        .desc("Número de linhas nas seções detalhadas")
                        .p(),
                    boolean("json", "json").desc("Saída das estatísticas como JSON").p(),
                ],
            ),
        )
        .globals(server_flags()),
        cmd(
            "mini",
            "Inicia a interface interativa mínima",
            with(
                vec![],
                vec![
                    continue_flag(),
                    session_flag(),
                    boolean("fork", "fork").desc("Ramifica a sessão ao continuar").p(),
                    flag("replay", "replay", Prim::Bool, Arity::Optional)
                        .desc("Restaura o histórico da sessão ao retomar e redimensionar (desative com --no-replay)")
                        .p(),
                    flag("replayLimit", "replay-limit", Prim::Int(IntCheck::None), Arity::Optional)
                        .desc("Limita o replay às N mensagens mais recentes (padrão: 200)")
                        .p(),
                    string("model", "model").alias("m").desc("Modelo a usar no formato provider/model").p(),
                    string("agent", "agent").desc("Agente a usar").p(),
                    string("prompt", "prompt").alias("p").desc("Prompt a usar").p(),
                    boolean("demo", "demo").hidden().p(),
                ],
            ),
        )
        .globals(server_flags()),
        cmd(
            "run",
            "Roda o tsurugi com uma mensagem",
            with(
                with(
                    vec![],
                    vec![
                        arg("message", "message", "Message to send", ArgMode::Variadic { min: 0, max: None }),
                        continue_flag(),
                        session_flag(),
                        boolean("fork", "fork").desc("Ramifica a sessão antes de continuar").p(),
                        optional_value("worktree", "worktree", "name")
                            .alias("w")
                            .desc("Inicia uma nova sessão num novo worktree git, opcionalmente com este nome")
                            .p(),
                        string("model", "model").alias("m").desc("Modelo a usar no formato provider/model#variant").p(),
                        string("agent", "agent").desc("Agente a usar").p(),
                        format(&["default", "json"], "default"),
                        flag("file", "file", Prim::Str, Arity::Many { max: Some(100) }).alias("f").desc("Arquivo para anexar à mensagem").p(),
                        string("title", "title").desc("Título da sessão").p(),
                        boolean("archived", "archived")
                            .desc("Cria a sessão arquivada para ela ficar fora das listas de sessões (útil em scripts ou CI)")
                            .p(),
                        boolean("thinking", "thinking").desc("Mostra os blocos de pensamento").p(),
                    ],
                ),
                permission_params(),
            ),
        )
        .globals(server_flags()),
        group(
            "session",
            "Gerencia sessões",
            vec![
                cmd(
                    "list",
                    "Lista as sessões de nível superior do projeto atual, mais recentes primeiro",
                    with(
                        vec![],
                        vec![
                            flag("maxCount", "max-count", Prim::Int(IntCheck::Min(1)), Arity::Optional)
                                .alias("n")
                                .desc("Limita às N sessões mais recentes (padrão: 100)")
                                .p(),
                            format(&["table", "json"], "table"),
                        ],
                    ),
                ),
                cmd(
                    "delete",
                    "Apaga uma sessão e suas sessões filhas",
                    with(vec![], vec![arg("sessionID", "sessionID", "Session ID to delete", ArgMode::Required)]),
                ),
                cmd(
                    "export",
                    "Exporta os dados da sessão como JSON",
                    with(
                        vec![],
                        vec![
                            arg("session", "session", "Session ID to export", ArgMode::Optional),
                            boolean("sanitize", "sanitize").desc("Oculta dados sensíveis da transcrição e de arquivos").p(),
                        ],
                    ),
                ),
                cmd(
                    "import",
                    "Importa dados de sessão de um arquivo JSON ou URL",
                    with(
                        vec![],
                        vec![
                            arg("file", "file", "JSON file or URL to import", ArgMode::Required),
                            string("directory", "directory").desc("Diretório onde importar a sessão").p(),
                        ],
                    ),
                ),
            ],
        )
        .globals(server_flags()),
        group(
            "service",
            "Gerencia o servidor em segundo plano",
            vec![
                cmd("start", "Inicia o servidor em segundo plano", vec![]),
                cmd("restart", "Reinicia o servidor em segundo plano", vec![]),
                cmd("status", "Mostra o status do servidor em segundo plano", vec![]),
                cmd("stop", "Para o servidor em segundo plano", vec![]),
                cmd("get", "Obtém a configuração do serviço", vec![
                    arg("key", "key", "Service setting or env", ArgMode::Optional),
                    arg("name", "name", "Environment variable name", ArgMode::Optional),
                ]),
                cmd("set", "Define a configuração do serviço", vec![
                    arg("key", "key", "Service setting or env", ArgMode::Required),
                    arg("value", "value", "Setting value or environment variable name", ArgMode::Required),
                    arg("nestedValue", "env-value", "Environment variable value", ArgMode::Optional),
                ]),
                cmd("unset", "Limpa a configuração do serviço", vec![
                    arg("key", "key", "Service setting or env", ArgMode::Required),
                    arg("name", "name", "Environment variable name", ArgMode::Optional),
                ]),
            ],
        ),
        cmd("reload", "Recarrega a configuração", vec![]).globals(server_flags()),
        group(
            "machine",
            "Gerencia máquinas remotas",
            vec![
                cmd("add", "Adiciona uma máquina e imprime uma string de entrada única", vec![
                    arg("name", "name", "Name of the machine", ArgMode::Required),
                    server_url_flag("Use an external HTTP(S) server URL in the join string"),
                    boolean("replace", "replace").desc("Substitui a chave de uma máquina já pareada").p(),
                ]),
                cmd("list", "Lista máquinas", vec![]),
                cmd("remove", "Remove uma máquina", vec![arg("name", "name", "Name of the machine", ArgMode::Required)]),
                cmd("update", "Atualiza o worker de uma máquina", vec![
                    arg("name", "name", "Name of the machine", ArgMode::Optional),
                    boolean("all", "all").desc("Atualiza todas as máquinas online").p(),
                    string("to", "to").desc("Versão do worker para atualizar, como 0.2.0 (padrão: a recomendada por este servidor)").p(),
                    boolean("force", "force").desc("Para comandos em execução e encaminhamentos de porta em vez de esperar por eles").p(),
                    boolean("wait", "wait").desc("Aguarda cada máquina reconectar na nova versão").p(),
                ]),
            ],
        )
        .globals(server_flags()),
        cmd("pair", "Imprime links únicos para conectar um navegador ou app", vec![
            server_url_flag("Use an external HTTP(S) server URL in pairing links"),
            boolean("remote", "remote")
                .desc("Pareia pelo endereço remoto OpenTunnel, ativando o acesso remoto se necessário (expõe o servidor à internet)")
                .p(),
            boolean("yes", "yes")
                .alias("y")
                .desc("Aceita expor o servidor à internet quando --remote ativa o acesso remoto pela primeira vez (obrigatório sem terminal interativo)")
                .p(),
        ]),
        cmd("serve", "Inicia a API v2 e o servidor web", vec![
            string("hostname", "hostname").p(),
            flag("port", "port", Prim::Int(IntCheck::Between(0, 65_535)), Arity::Optional).p(),
            flag("cors", "cors", Prim::NonEmpty, Arity::Many { max: None })
                .desc("Origem CORS adicional permitida (repita para várias origens)")
                .p(),
            boolean("service", "service").p(),
            boolean("stdio", "stdio").p(),
        ]),
    ];
    root
}
