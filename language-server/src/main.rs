mod eval;
mod text;

use std::collections::HashMap;

use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CodeActionParams,
    CodeActionProviderCapability, CodeActionResponse, InitializeParams, InitializeResult,
    InitializedParams, MessageType, ServerCapabilities, TextDocumentContentChangeEvent,
    TextDocumentSyncCapability, TextDocumentSyncKind, TextEdit, Url, WorkspaceEdit,
};
use tower_lsp::{Client, LanguageServer, LspService, Server};

#[derive(Default)]
struct Backend {
    client: Option<Client>,
    documents: tokio::sync::RwLock<HashMap<Url, String>>,
}

impl Backend {
    fn with_client(client: Client) -> Self {
        Self {
            client: Some(client),
            documents: tokio::sync::RwLock::new(HashMap::new()),
        }
    }

    async fn document(&self, uri: &Url) -> Option<String> {
        self.documents.read().await.get(uri).cloned()
    }

    async fn store_document(&self, uri: Url, text: String) {
        self.documents.write().await.insert(uri, text);
    }

    async fn update_document(&self, uri: Url, changes: Vec<TextDocumentContentChangeEvent>) {
        if let Some(change) = changes.into_iter().last() {
            self.store_document(uri, change.text).await;
        }
    }

    fn selection_action(&self, uri: &Url, range: tower_lsp::lsp_types::Range, selected_text: &str) -> Option<CodeActionOrCommand> {
        let expression = text::extract_expression(selected_text)?;
        let result = eval::evaluate_expression(&expression).ok()?;
        let replacement = text::format_selection(&expression, &result);

        Some(code_action(
            "Calculate selection",
            uri,
            range,
            replacement,
        ))
    }

    fn line_action(&self, uri: &Url, document: &str, line: u32) -> Option<CodeActionOrCommand> {
        let original_line = text::line_text(document, line)?;
        let expression = text::extract_expression(original_line)?;
        let result = eval::evaluate_expression(&expression).ok()?;
        let replacement = text::format_line(original_line, &expression, &result);
        let range = text::line_range(document, line)?;

        Some(code_action(
            "Calculate expression on line",
            uri,
            range,
            replacement,
        ))
    }

    async fn log_info(&self, message: &str) {
        if let Some(client) = &self.client {
            client.log_message(MessageType::INFO, message).await;
        }
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for Backend {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            server_info: None,
            capabilities: ServerCapabilities {
                code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
                text_document_sync: Some(TextDocumentSyncCapability::Kind(TextDocumentSyncKind::FULL)),
                ..ServerCapabilities::default()
            },
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.log_info("inline-calc language server initialized").await;
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: tower_lsp::lsp_types::DidOpenTextDocumentParams) {
        self.store_document(params.text_document.uri, params.text_document.text)
            .await;
    }

    async fn did_change(&self, params: tower_lsp::lsp_types::DidChangeTextDocumentParams) {
        self.update_document(params.text_document.uri, params.content_changes)
            .await;
    }

    async fn did_close(&self, params: tower_lsp::lsp_types::DidCloseTextDocumentParams) {
        self.documents.write().await.remove(&params.text_document.uri);
    }

    async fn code_action(&self, params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        let uri = params.text_document.uri;
        let Some(document) = self.document(&uri).await else {
            return Ok(None);
        };

        let range = params.range;
        let mut actions = Vec::new();

        if !text::range_is_empty(&range) && range.start.line == range.end.line {
            if let Some(selected_text) = text::slice_range(&document, &range) {
                if let Some(action) = self.selection_action(&uri, range.clone(), &selected_text) {
                    actions.push(action);
                }
            }
        }

        if let Some(action) = self.line_action(&uri, &document, range.start.line) {
            actions.push(action);
        }

        if actions.is_empty() {
            Ok(None)
        } else {
            Ok(Some(actions))
        }
    }
}

fn code_action(
    title: &str,
    uri: &Url,
    range: tower_lsp::lsp_types::Range,
    replacement: String,
) -> CodeActionOrCommand {
    let mut changes = HashMap::new();
    changes.insert(uri.clone(), vec![TextEdit { range, new_text: replacement }]);

    CodeActionOrCommand::CodeAction(CodeAction {
        title: title.to_string(),
        kind: Some(CodeActionKind::REFACTOR_REWRITE),
        diagnostics: None,
        edit: Some(WorkspaceEdit {
            changes: Some(changes),
            document_changes: None,
            change_annotations: None,
        }),
        command: None,
        is_preferred: None,
        disabled: None,
        data: None,
    })
}

#[tokio::main]
async fn main() {
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(Backend::with_client);
    Server::new(stdin, stdout, socket).serve(service).await;
}
