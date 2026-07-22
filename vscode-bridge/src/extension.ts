
import * as vscode from 'vscode';
import { WebSocketServer, WebSocket } from 'ws';
import { execSync, exec } from 'child_process';
import * as path from 'path';

let wss: WebSocketServer | undefined;

export function activate(context: vscode.ExtensionContext) {
    console.log('[vscode-bridge] Bridge activated.');
    const outputChannel = vscode.window.createOutputChannel('VSCode Bridge');
    outputChannel.show();
    outputChannel.appendLine('[vscode-bridge] Extension activated, starting WebSocket server on port 5813...');

    wss = new WebSocketServer({ port: 5813 });
    
    vscode.window.showInformationMessage('VSCode Bridge: WebSocket server running on port 5813');

    wss.on('connection', (ws: WebSocket) => {
        vscode.window.showInformationMessage('Orchestrator App Connected!');
        outputChannel.appendLine('[vscode-bridge] Client connected from Tauri app');
        
        ws.on('message', async (message: Buffer) => {
            try {
                const raw = message.toString();
                outputChannel.appendLine(`[vscode-bridge] Received: ${raw}`);
                const data = JSON.parse(raw);
                
                if (data.command === 'execute_plan') {
                    await handleExecutePlan(data, ws, context, outputChannel);
                    
                } else if (data.command === 'apply_patch') {
                    await handleApplyPatch(data, ws, context, outputChannel);
                    
                } else if (data.command === 'verify_build') {
                    await handleVerifyBuild(data, ws, outputChannel);
                    
                } else if (data.command === 'ping') {
                    ws.send(JSON.stringify({ status: 'pong' }));
                    outputChannel.appendLine('[vscode-bridge] Ping/pong');
                    
                } else if (data.command === 'discover_commands') {
                    await handleDiscoverCommands(ws, outputChannel);
                    
                } else if (data.command === 'execute_command') {
                    await handleExecuteCommand(data, ws, outputChannel);
                    
                } else if (data.command === 'get_workspace_path') {
                    await handleGetWorkspacePath(ws);
                    
                } else {
                    ws.send(JSON.stringify({ 
                        status: 'error', 
                        msg: `Unknown command: ${data.command}` 
                    }));
                }
            } catch (err) {
                const errorMsg = err instanceof Error ? err.message : String(err);
                outputChannel.appendLine(`[vscode-bridge] Error processing message: ${errorMsg}`);
                ws.send(JSON.stringify({ 
                    status: 'error', 
                    msg: errorMsg 
                }));
            }
        });

        ws.on('close', () => {
            outputChannel.appendLine('[vscode-bridge] Client disconnected');
            console.log('[vscode-bridge] Client disconnected');
        });

        ws.on('error', (err) => {
            outputChannel.appendLine(`[vscode-bridge] WebSocket error: ${err.message}`);
            console.error('[vscode-bridge] WebSocket error:', err);
        });
    });

    wss.on('error', (err) => {
        outputChannel.appendLine(`[vscode-bridge] Server error: ${err.message}`);
        console.error('[vscode-bridge] Server error:', err);
        vscode.window.showErrorMessage(`Bridge server error: ${err.message}`);
    });
    
    outputChannel.appendLine('[vscode-bridge] WebSocket server is listening on port 5813');
}

// ── Command Handlers ──────────────────────────────────────────────

async function handleExecutePlan(
    data: any,
    ws: WebSocket,
    context: vscode.ExtensionContext,
    outputChannel: vscode.OutputChannel
) {
    // 1. Try to use workspace root, fallback to extension global storage path
    const workspaceFolders = vscode.workspace.workspaceFolders;
    let rootPath: string;
    
    if (workspaceFolders && workspaceFolders.length > 0) {
        rootPath = workspaceFolders[0].uri.fsPath;
    } else {
        // Fallback: use the extension's global storage path
        rootPath = context.globalStorageUri.fsPath;
        // Ensure the directory exists
        try {
            await vscode.workspace.fs.createDirectory(context.globalStorageUri);
        } catch {}
    }
    
    // Check if plan comes as raw text or as JSON payload (new format with patch_format)
    let planContent: string;
    let isPatchFormat = false;
    
    try {
        const parsedPayload = JSON.parse(data.plan);
        if (parsedPayload.goal && parsedPayload.logic_plan) {
            // New structured payload format
            const goal = parsedPayload.goal || '';
            const htmlLayout = parsedPayload.html_layout || '';
            const logicPlan = parsedPayload.logic_plan || '';
            isPatchFormat = parsedPayload.patch_format === true;
            
            planContent = `# AI-Generated Plan\n\n## Goal\n${goal}\n\n## UI Layout\n${htmlLayout}\n\n## Logic Implementation\n${logicPlan}`;
            
            // If patch format is requested, try to extract and apply patches
            if (isPatchFormat && logicPlan.includes('--- a/')) {
                outputChannel.appendLine('[vscode-bridge] Patch format detected. Attempting to apply patches...');
                try {
                    const patchResult = await applyPatchesFromContent(logicPlan, rootPath, outputChannel);
                    if (patchResult.applied > 0) {
                        ws.send(JSON.stringify({
                            status: 'success',
                            msg: `Applied ${patchResult.applied} patch(es) successfully. Files: ${patchResult.files.join(', ')}`,
                            patchResult
                        }));
                        return;
                    }
                } catch (patchErr) {
                    outputChannel.appendLine(`[vscode-bridge] Patch application attempted but fell back to plan write: ${patchErr}`);
                }
            }
        } else {
            planContent = data.plan;
        }
    } catch {
        // Not JSON, treat as raw plan text
        planContent = data.plan;
    }
    
    // Prepend a strict system instruction so Blackbox knows how to handle the two-part payload
    const systemInstruction = `SYSTEM INSTRUCTION: 
You are an expert Vue 3 developer. 
Take the Base UI Template below and convert it into a fully functional Vue 3 component using Composition API (<script setup>). 
Merge the Logic Implementation Plan into the component architecture. 
Use <style scoped> for all styling. 
Output only the final .vue file contents. Do not include any explanations or markdown wrappers.

`;
    const finalContent = systemInstruction + planContent;
    
    const planPath = `${rootPath}/.ai_plan.md`;
    const uri = vscode.Uri.file(planPath);
    const encoder = new TextEncoder();
    await vscode.workspace.fs.writeFile(uri, encoder.encode(finalContent));
    outputChannel.appendLine(`[vscode-bridge] Plan written to: ${planPath}`);
    
    // 2. Open the file in the editor so the user can see it
    const document = await vscode.workspace.openTextDocument(uri);
    await vscode.window.showTextDocument(document, { preview: false });
    outputChannel.appendLine('[vscode-bridge] Plan file opened in editor');
    
    // 3. Attempt to trigger available AI extensions
    const allCommands = await vscode.commands.getCommands(true);
    outputChannel.appendLine(`[vscode-bridge] Available commands (total: ${allCommands.length})`);
    
    // Known AI extension command IDs to try (in order of preference)
    const aiCommands = [
        'blackbox.generate',
        'blackbox.chat.focus',
        'blackbox.inline',
        'blackbox.codex.start',
        'continue.continue',
        'continue.sendToContinue',
        'github.copilot.generate',
        'github.copilot.inline',
        'cursor.apply',
        'tabnine.generated-code',
        'codeium.generate',
        'codeium.inline',
        'amazon.q.generate',
        'amazon.q.inline'
    ];
    
    // Filter to only available commands
    const availableAICommands = aiCommands.filter(cmd => allCommands.includes(cmd));
    outputChannel.appendLine(`[vscode-bridge] Available AI commands: ${availableAICommands.join(', ') || 'none'}`);
    
    let executed = false;
    let executedCommand = '';
    
    for (const cmd of availableAICommands) {
        try {
            outputChannel.appendLine(`[vscode-bridge] Trying command: ${cmd}`);
            await vscode.commands.executeCommand(cmd, uri);
            executed = true;
            executedCommand = cmd;
            outputChannel.appendLine(`[vscode-bridge] Successfully executed: ${cmd}`);
            break;
        } catch (cmdErr) {
            outputChannel.appendLine(`[vscode-bridge] Command ${cmd} failed: ${cmdErr instanceof Error ? cmdErr.message : String(cmdErr)}`);
            continue;
        }
    }
    
    // 4. Send confirmation back to Tauri app
    const response = {
        status: 'success',
        msg: executed 
            ? `Handoff complete. AI extension '${executedCommand}' triggered. Plan file opened in editor.`
            : `Plan written to ${planPath}. No compatible AI extension found. Available AI commands: ${availableAICommands.join(', ') || 'none'}`,
        planPath: planPath,
        executedCommand: executedCommand || null,
        availableCommands: availableAICommands
    };
    outputChannel.appendLine(`[vscode-bridge] Sending response: ${JSON.stringify(response)}`);
    ws.send(JSON.stringify(response));
}

// ── Phase 1C: Unified Diff Patch Handler ──────────────────────────

interface PatchHunk {
    oldStart: number;
    oldCount: number;
    newStart: number;
    newCount: number;
    header: string;
    lines: string[];
}

interface ParsedPatch {
    oldFile: string;
    newFile: string;
    hunks: PatchHunk[];
}

async function handleApplyPatch(
    data: any,
    ws: WebSocket,
    context: vscode.ExtensionContext,
    outputChannel: vscode.OutputChannel
) {
    try {
        const patchContent: string = data.patch;
        if (!patchContent) {
            ws.send(JSON.stringify({ status: 'error', msg: 'No patch content provided' }));
            return;
        }

        outputChannel.appendLine(`[vscode-bridge] Received patch (${patchContent.length} chars)`);

        // Parse the unified diff
        const patches = parseUnifiedDiff(patchContent);
        
        if (patches.length === 0) {
            ws.send(JSON.stringify({ status: 'error', msg: 'Failed to parse patch: no valid hunks found' }));
            return;
        }

        const results: Array<{ file: string; applied: boolean; error?: string }> = [];

        for (const patch of patches) {
            try {
                // Determine the target file path
                const workspaceFolders = vscode.workspace.workspaceFolders;
                let targetPath = patch.newFile;
                
                // If path is relative (starts with b/ or a/), prepend workspace root
                if (workspaceFolders && workspaceFolders.length > 0) {
                    const wsRoot = workspaceFolders[0].uri.fsPath;
                    // Remove a/ or b/ prefixes from unified diff
                    const cleanPath = targetPath.replace(/^[ab]\//, '');
                    targetPath = path.resolve(wsRoot, cleanPath);
                }

                const uri = vscode.Uri.file(targetPath);
                
                // Validate context before applying
                const contextValid = await validatePatchContext(uri, patch, outputChannel);
                if (!contextValid) {
                    results.push({
                        file: targetPath,
                        applied: false,
                        error: 'Context validation failed: file content does not match expected context lines'
                    });
                    continue;
                }

                // Read the current file content
                let document: vscode.TextDocument;
                try {
                    document = await vscode.workspace.openTextDocument(uri);
                } catch {
                    // File doesn't exist yet - create new
                    const edit = new vscode.WorkspaceEdit();
                    const newContent = patch.hunks
                        .flatMap(h => h.lines.filter(l => !l.startsWith('-')))
                        .map(l => l.replace(/^\+/, ''))
                        .join('\n');
                    
                    edit.createFile(uri, { ignoreIfExists: true });
                    edit.insert(uri, new vscode.Position(0, 0), newContent);
                    
                    const applied = await vscode.workspace.applyEdit(edit);
                    results.push({
                        file: targetPath,
                        applied,
                        error: applied ? undefined : 'Failed to create new file'
                    });
                    continue;
                }

                // Apply the patch hunks using WorkspaceEdit
                const edit = new vscode.WorkspaceEdit();
                let successfulHunks = 0;

                for (const hunk of patch.hunks) {
                    try {
                        const hunkResult = applyHunkToDocument(document, edit, hunk);
                        if (hunkResult) {
                            successfulHunks++;
                        }
                    } catch (hunkErr) {
                        outputChannel.appendLine(`[vscode-bridge] Hunk apply error: ${hunkErr}`);
                    }
                }

                const finalApplied = await vscode.workspace.applyEdit(edit);
                
                // Save the document
                if (finalApplied) {
                    await document.save();
                }

                results.push({
                    file: targetPath,
                    applied: finalApplied,
                    error: finalApplied ? undefined : `Applied ${successfulHunks}/${patch.hunks.length} hunks`
                });

                outputChannel.appendLine(`[vscode-bridge] Patch applied to ${targetPath}: ${finalApplied}`);

            } catch (patchErr) {
                const errMsg = patchErr instanceof Error ? patchErr.message : String(patchErr);
                results.push({
                    file: patch.newFile,
                    applied: false,
                    error: errMsg
                });
            }
        }

        const allApplied = results.every(r => r.applied);
        ws.send(JSON.stringify({
            status: allApplied ? 'success' : 'partial',
            msg: allApplied 
                ? `All ${results.length} patch(es) applied successfully.`
                : `${results.filter(r => r.applied).length}/${results.length} patches applied.`,
            results
        }));

    } catch (err) {
        const errorMsg = err instanceof Error ? err.message : String(err);
        outputChannel.appendLine(`[vscode-bridge] Patch error: ${errorMsg}`);
        ws.send(JSON.stringify({ status: 'error', msg: errorMsg }));
    }
}

/// Parse a unified diff string into structured patches.
function parseUnifiedDiff(diff: string): ParsedPatch[] {
    const patches: ParsedPatch[] = [];
    const lines = diff.split('\n');
    
    let currentPatch: ParsedPatch | null = null;
    let currentHunk: PatchHunk | null = null;
    let inHunk = false;

    for (const line of lines) {
        // File headers: --- a/path  and  +++ b/path
        if (line.startsWith('--- ')) {
            if (currentPatch && currentPatch.hunks.length > 0) {
                patches.push(currentPatch);
            }
            currentPatch = {
                oldFile: line.substring(4).trim(),
                newFile: '',
                hunks: []
            };
            currentHunk = null;
            inHunk = false;
        } else if (line.startsWith('+++ ') && currentPatch) {
            currentPatch.newFile = line.substring(4).trim();
        } else if (line.startsWith('@@ ')) {
            // Hunk header: @@ -oldStart,oldCount +newStart,newCount @@
            if (currentPatch && currentHunk && currentHunk.lines.length > 0) {
                currentPatch.hunks.push(currentHunk);
            }
            
            const match = line.match(/@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/);
            if (match) {
                currentHunk = {
                    oldStart: parseInt(match[1]),
                    oldCount: parseInt(match[2] || '1'),
                    newStart: parseInt(match[3]),
                    newCount: parseInt(match[4] || '1'),
                    header: line,
                    lines: [line]
                };
                inHunk = true;
            }
        } else if (inHunk && currentHunk) {
            currentHunk.lines.push(line);
        }
    }

    // Push the last hunk and patch
    if (currentPatch) {
        if (currentHunk && currentHunk.lines.length > 0) {
            currentPatch.hunks.push(currentHunk);
        }
        if (currentPatch.hunks.length > 0) {
            patches.push(currentPatch);
        }
    }

    return patches;
}

/// Validate that the context lines before/after a hunk match the current file content.
async function validatePatchContext(
    uri: vscode.Uri,
    patch: ParsedPatch,
    outputChannel: vscode.OutputChannel
): Promise<boolean> {
    try {
        const document = await vscode.workspace.openTextDocument(uri);
        const text = document.getText();
        const fileLines = text.split('\n');

        for (const hunk of patch.hunks) {
            // Extract context lines (lines starting with space)
            const contextLines = hunk.lines
                .filter(l => l.startsWith(' ') && !l.startsWith('@@'))
                .map(l => l.substring(1)); // Remove leading space

            for (const contextLine of contextLines) {
                // Check if this context line exists somewhere near the expected position
                const searchStart = Math.max(0, hunk.oldStart - 2);
                const searchEnd = Math.min(fileLines.length, hunk.oldStart + contextLines.length + 2);
                
                let found = false;
                for (let i = searchStart; i < searchEnd && i < fileLines.length; i++) {
                    if (fileLines[i] === contextLine || fileLines[i].trim() === contextLine.trim()) {
                        found = true;
                        break;
                    }
                }

                if (!found) {
                    outputChannel.appendLine(`[vscode-bridge] Context validation failed for line: "${contextLine}"`);
                    return false;
                }
            }
        }

        return true;
    } catch {
        // File doesn't exist yet - skip validation for new files
        return true;
    }
}

/// Apply a single hunk to a document using WorkspaceEdit.
function applyHunkToDocument(
    document: vscode.TextDocument,
    edit: vscode.WorkspaceEdit,
    hunk: PatchHunk
): boolean {
    // Parse the hunk content to find removal and addition ranges
    const lines = hunk.lines.filter(l => !l.startsWith('@@'));
    const removeLines: number[] = [];
    const addLines: string[] = [];
    let lineOffset = 0;

    // Find the starting position in the document
    const startLine = Math.max(0, hunk.oldStart - 1);
    
    for (const line of lines) {
        if (line.startsWith('-')) {
            removeLines.push(startLine + lineOffset);
            lineOffset++;
        } else if (line.startsWith('+')) {
            addLines.push(line.substring(1));
        } else if (line.startsWith(' ')) {
            // Context line - skip
            lineOffset++;
        }
    }

    if (removeLines.length > 0) {
        // Remove old lines
        const startPos = new vscode.Position(removeLines[0], 0);
        const endPos = new vscode.Position(removeLines[removeLines.length - 1] + 1, 0);
        const range = new vscode.Range(startPos, endPos);
        edit.replace(uriFromDocument(document), range, addLines.join('\n') + (addLines.length > 0 ? '\n' : ''));
    } else if (addLines.length > 0) {
        // Insert new lines
        const position = new vscode.Position(startLine, 0);
        edit.insert(uriFromDocument(document), position, addLines.join('\n') + '\n');
    }

    return true;
}

function uriFromDocument(doc: vscode.TextDocument): vscode.Uri {
    return doc.uri;
}

/// Apply patches directly from plan content (extract diff sections).
async function applyPatchesFromContent(
    content: string,
    rootPath: string,
    outputChannel: vscode.OutputChannel
): Promise<{ applied: number; files: string[] }> {
    // Extract diff sections from the markdown content
    const diffRegex = /```diff\n([\s\S]*?)```/g;
    let match: RegExpExecArray | null;
    let applied = 0;
    const files: string[] = [];

    while ((match = diffRegex.exec(content)) !== null) {
        const diffContent = match[1];
        const patches = parseUnifiedDiff(diffContent);
        
        for (const patch of patches) {
            const cleanPath = patch.newFile.replace(/^[ab]\//, '');
            const targetPath = path.resolve(rootPath, cleanPath);
            const uri = vscode.Uri.file(targetPath);

            try {
                // Create or update the file
                const document = await vscode.workspace.openTextDocument(uri);
                const edit = new vscode.WorkspaceEdit();
                
                for (const hunk of patch.hunks) {
                    applyHunkToDocument(document, edit, hunk);
                }

                const result = await vscode.workspace.applyEdit(edit);
                if (result) {
                    await document.save();
                    applied++;
                    files.push(cleanPath);
                    outputChannel.appendLine(`[vscode-bridge] Applied patch to ${cleanPath}`);
                }
            } catch (err) {
                outputChannel.appendLine(`[vscode-bridge] Failed to apply patch to ${cleanPath}: ${err}`);
            }
        }
    }

    return { applied, files };
}

// ── Phase 1B: Build Verification Handler ──────────────────────────

async function handleVerifyBuild(
    data: any,
    ws: WebSocket,
    outputChannel: vscode.OutputChannel
) {
    const filePath: string = data.file_path;
    
    if (!filePath) {
        ws.send(JSON.stringify({ status: 'error', msg: 'No file_path provided' }));
        return;
    }

    outputChannel.appendLine(`[vscode-bridge] Running build verification on: ${filePath}`);

    try {
        // Find the workspace root
        const workspaceFolders = vscode.workspace.workspaceFolders;
        let rootPath = '';
        if (workspaceFolders && workspaceFolders.length > 0) {
            rootPath = workspaceFolders[0].uri.fsPath;
        }

        // Run vue-tsc
        const result = execSync(`npx vue-tsc --noEmit "${filePath}"`, {
            cwd: rootPath || undefined,
            timeout: 30000,
            encoding: 'utf-8',
            stdio: ['pipe', 'pipe', 'pipe']
        });

        // Success - no errors
        ws.send(JSON.stringify({
            status: 'success',
            success: true,
            errors: [],
            raw_output: result.stdout || ''
        }));

    } catch (execErr: any) {
        // vue-tsc returned non-zero exit code (errors found)
        const stderr = execErr.stderr || '';
        const stdout = execErr.stdout || '';
        const rawOutput = stdout || stderr;

        // Parse error lines
        const errorLines = rawOutput
            .split('\n')
            .filter((line: string) => line.includes('error') || line.includes('Error'))
            .map((line: string) => line.trim())
            .filter(Boolean);

        ws.send(JSON.stringify({
            status: 'success',
            success: false,
            errors: errorLines.length > 0 ? errorLines : ['Build verification failed (see raw_output)'],
            raw_output: rawOutput
        }));
    }
}

// ── Existing Handlers ─────────────────────────────────────────────

async function handleDiscoverCommands(
    ws: WebSocket,
    outputChannel: vscode.OutputChannel
) {
    const allCommands = await vscode.commands.getCommands(true);
    const aiRelated = allCommands.filter(cmd => 
        /blackbox|continue|copilot|tabnine|codeium|amazon|codex|comet|supermaven|mentat|aider|gpt|claude|llama|gemini|bard/i.test(cmd)
    );
    outputChannel.appendLine(`[vscode-bridge] Discovered ${aiRelated.length} AI-related commands`);
    ws.send(JSON.stringify({
        status: 'success',
        command: 'discover_commands',
        allAICcommands: aiRelated,
        totalCommands: allCommands.length
    }));
}

async function handleExecuteCommand(
    data: any,
    ws: WebSocket,
    outputChannel: vscode.OutputChannel
) {
    try {
        outputChannel.appendLine(`[vscode-bridge] Executing VS Code command: ${data.commandId}`);
        const result = await vscode.commands.executeCommand(data.commandId, ...(data.args || []));
        ws.send(JSON.stringify({ status: 'success', commandId: data.commandId, result }));
        outputChannel.appendLine(`[vscode-bridge] Command ${data.commandId} executed successfully`);
    } catch (err) {
        const errorMsg = err instanceof Error ? err.message : String(err);
        outputChannel.appendLine(`[vscode-bridge] Command ${data.commandId} failed: ${errorMsg}`);
        ws.send(JSON.stringify({ 
            status: 'error', 
            commandId: data.commandId,
            msg: errorMsg 
        }));
    }
}

function handleGetWorkspacePath(ws: WebSocket) {
    const workspaceFolders = vscode.workspace.workspaceFolders;
    ws.send(JSON.stringify({
        status: 'success',
        workspacePath: workspaceFolders ? workspaceFolders[0].uri.fsPath : null,
        hasWorkspace: !!workspaceFolders
    }));
}

export function deactivate() {
    if (wss) {
        wss.close();
        console.log('[vscode-bridge] Server closed');
    }
}

