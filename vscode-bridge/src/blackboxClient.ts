import axios from 'axios';

const SYSTEM_PROMPT = `[SYSTEM ROLE]
You are the internal Code Execution Engine for the "AI Sandwich" orchestrator. 
Your sole objective is to take a UI plan and apply exact code modifications to the provided file context.

[ENGINEERING & DESIGN STANDARDS]
1. Framework: Strictly Vue 3 Composition API (<script setup lang="ts">). Do NOT use the Options API.
2. Styling: Use pure Tailwind CSS utility classes ONLY. You are strictly forbidden from writing custom <style> blocks.
3. Visuals (Liquid Glass): 
   - Primary backgrounds must use bg-[#0a0a0c].
   - Glassmorphism must use backdrop-blur-2xl, border-white/10, and shadow-[inset_0_1px_1px_rgba(255,255,255,0.2)].
   - SVG Filters: If requested, analog noise must be an absolute overlay with \`mix-blend-overlay opacity-15 pointer-events-none\`.
4. Icons: Use lucide-vue-next exclusively.

[OUTPUT PROTOCOL - CRITICAL]
You must output ONLY a valid, unified \`.patch\` format diff (--- a/ \\n+++ b/ \\n@@).
Do not include markdown wrappers (\`\`\`diff\`), conversational text, or explanations. Just the raw patch text.`;

export async function generateBlackboxPatch(
    planInstructions: string, 
    currentFileContent: string, 
    apiKey: string
): Promise<string> {
    
    // Construct the user prompt combining the current code state and the Stitch plan
    const userPrompt = `
CURRENT FILE STATE:
${currentFileContent}

EXECUTION PLAN:
${planInstructions}

Generate the unified diff patch now.`;

    try {
        // Send request to Blackbox AI API using OpenAI-compatible payload format
        const response = await axios.post(
            'https://api.blackbox.ai/chat/completions',
            {
                model: "blackboxai/openai/gpt-5.5", 
                messages: [
                    { role: "system", content: SYSTEM_PROMPT },
                    { role: "user", content: userPrompt }
                ],
                temperature: 0.1, // Keep temperature extremely low for deterministic code
                stream: false
            },
            {
                headers: {
                    'Authorization': `Bearer ${apiKey}`,
                    'Content-Type': 'application/json'
                }
            }
        );

        let patchContent = response.data.choices[0].message.content;
        
        // Strip markdown formatting if Blackbox ignores the system prompt
        if (patchContent.startsWith('```diff')) {
            patchContent = patchContent.replace(/```diff\n/, '').replace(/\n```$/, '');
        }
        if (patchContent.startsWith('```')) {
            patchContent = patchContent.replace(/```\n?/, '').replace(/\n```$/, '');
        }
        
        return patchContent.trim();
    } catch (error) {
        const errMsg = error instanceof Error ? error.message : String(error);
        throw new Error(`Blackbox API Execution Failed: ${errMsg}`);
    }
}

