import * as vscode from 'vscode';
import { WebSocketServer } from 'ws';
import { generateBlackboxPatch } from './blackboxClient';
import { applyUnifiedPatch } from './patcher';

let wss: WebSocketServer | null = null;

export function activate(context: vscode.ExtensionContext) {
    // 1. Initialize WebSocket Server on Port 5813
    wss = new WebSocketServer({ port: 5813 });

    console.log("AI Sandwich: VS Code Bridge active on ws://127.0.0.1:5813");

    wss.on('connection', (ws) => {
        vscode.window.showInformationMessage('AI Sandwich: Orchestrator Connected');

        ws.on('message', async (data) => {
            try {
                const payload = JSON.parse(data.toString());
                
                if (payload.action === 'EXECUTE_PLAN') {
                    // 2. Resolve the target file in the VS Code Workspace
                    const fileUri = vscode.Uri.file(payload.targetFile);
                    const document = await vscode.workspace.openTextDocument(fileUri);
                    const currentFileContent = document.getText();

                    // 3. Request the Patch from Blackbox AI
                    vscode.window.showStatusBarMessage(`Blackbox AI: Generating patch for ${payload.targetFile}...`, 3000);
                    const rawPatch = await generateBlackboxPatch(
                        payload.planInstructions, 
                        currentFileContent, 
                        payload.blackboxApiKey
                    );

                    // 4. Apply the Patch directly to the VS Code editor
                    await applyUnifiedPatch(fileUri, currentFileContent, rawPatch);
                    
                    ws.send(JSON.stringify({ status: 'SUCCESS', taskId: payload.taskId }));
                    vscode.window.showInformationMessage('AI Sandwich: Patch applied successfully.');
                } else if (payload.command === 'ping') {
                    ws.send(JSON.stringify({ status: 'pong' }));
                } else if (payload.command === 'discover_commands') {
                    const allCommands = await vscode.commands.getCommands(true);
                    const aiRelated = allCommands.filter(cmd => 
                        /blackbox|continue|copilot|tabnine|codeium|amazon|codex|comet|supermaven|mentat|aider|gpt|claude|llama|gemini|bard/i.test(cmd)
                    );
                    ws.send(JSON.stringify({
                        status: 'success',
                        allAICcommands: aiRelated,
                        totalCommands: allCommands.length
                    }));
                }
            } catch (error) {
                const errMsg = error instanceof Error ? error.message : String(error);
                ws.send(JSON.stringify({ status: 'FAILED', error: errMsg }));
                vscode.window.showErrorMessage(`AI Sandwich Error: ${errMsg}`);
            }
        });
    });
}

export function deactivate() {
    if (wss) {
        wss.close();
    }
}

