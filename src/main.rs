use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, Copy)]
enum Provider {
    OpenRouter,
    Ollama,
    OpenCode,
    NvidiaNim,
    HuggingFace,
    LmStudio,
}

impl Provider {
    fn all() -> &'static [&'static str] {
        &["openrouter", "ollama", "opencode", "nvidia-nim", "huggingface", "lmstudio"]
    }

    fn url(self) -> &'static str {
        match self {
            Provider::OpenRouter => "https://openrouter.ai/api/v1/models",
            Provider::Ollama => "http://localhost:11434/api/tags",
            Provider::OpenCode => "https://opencode.ai/zen/v1/models",
            Provider::NvidiaNim => "https://integrate.api.nvidia.com/v1/models",
            Provider::HuggingFace => "https://huggingface.co/api/models",
            Provider::LmStudio => "http://localhost:1234/v1/models",
        }
    }
}

impl fmt::Display for Provider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Provider::OpenRouter => "openrouter",
                Provider::Ollama => "ollama",
                Provider::OpenCode => "opencode",
                Provider::NvidiaNim => "nvidia-nim",
                Provider::HuggingFace => "huggingface",
                Provider::LmStudio => "lmstudio",
            }
        )
    }
}

#[derive(Debug, Deserialize)]
struct OrResponse {
    data: Vec<OrModel>,
}

#[derive(Debug, Deserialize, Serialize)]
struct OrModel {
    id: String,
    name: Option<String>,
    description: Option<String>,
    architecture: Option<OrArchitecture>,
    pricing: Option<OrPricing>,
    #[serde(rename = "supported_parameters")]
    supported_parameters: Option<Vec<String>>,
    #[serde(rename = "top_provider")]
    top_provider: Option<OrTopProvider>,
    #[serde(rename = "context_length")]
    context_length: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
struct OrArchitecture {
    modality: Option<String>,
    #[serde(rename = "input_modalities")]
    input_modalities: Option<Vec<String>>,
    #[serde(rename = "output_modalities")]
    output_modalities: Option<Vec<String>>,
    tokenizer: Option<String>,
    #[serde(rename = "instruct_type")]
    instruct_type: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct OrPricing {
    prompt: Option<String>,
    completion: Option<String>,
    image: Option<String>,
    audio: Option<String>,
    request: Option<String>,
    #[serde(rename = "web_search")]
    web_search: Option<String>,
    #[serde(rename = "internal_reasoning")]
    internal_reasoning: Option<String>,
    #[serde(rename = "input_cache_read")]
    input_cache_read: Option<String>,
    #[serde(rename = "input_cache_write")]
    input_cache_write: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct OrTopProvider {
    #[serde(rename = "context_length")]
    context_length: Option<u64>,
    #[serde(rename = "max_completion_tokens")]
    max_completion_tokens: Option<u64>,
    #[serde(rename = "is_moderated")]
    is_moderated: Option<bool>,
}

#[derive(Debug, Serialize)]
struct FlatModel {
    id: String,
    name: Option<String>,
    provider: String,
    owner: Option<String>,
    context_length: Option<u64>,
    raw: Value,
}

#[derive(Parser, Debug)]
#[command(name = "openrouter-models", about = "List and filter models from OpenRouter and other providers")]
struct Args {
    #[arg(long, help = "Filter by modality (OpenRouter only)")]
    modality: Option<String>,

    #[arg(long, help = "Show only free models (OpenRouter only)")]
    free: bool,

    #[arg(long, help = "Show only paid models (OpenRouter only)")]
    paid: bool,

    #[arg(long, help = "Show only models with tool/function calling (OpenRouter only)")]
    tools: bool,

    #[arg(long, help = "Show only models with vision (OpenRouter only)")]
    vision: bool,

    #[arg(long, help = "Show only multimodal models (OpenRouter only)")]
    multimodal: bool,

    #[arg(long, help = "Filter by output modality (OpenRouter only)")]
    output: Option<String>,

    #[arg(short, long, help = "Output as pretty JSON")]
    json: bool,

    #[arg(
        long,
        help = "Provider mnemonic (openrouter, ollama, opencode, nvidia-nim, huggingface, lmstudio) or full API URL",
        default_value = "openrouter"
    )]
    provider: String,
}

fn pricing_val(s: &Option<String>) -> f64 {
    s.as_deref().unwrap_or("0").parse::<f64>().unwrap_or(0.0)
}

fn is_free(pricing: &Option<OrPricing>) -> bool {
    match pricing {
        Some(p) => {
            pricing_val(&p.prompt) == 0.0
                && pricing_val(&p.completion) == 0.0
                && pricing_val(&p.image) == 0.0
                && pricing_val(&p.audio) == 0.0
                && pricing_val(&p.request) == 0.0
                && pricing_val(&p.web_search) == 0.0
                && pricing_val(&p.internal_reasoning) == 0.0
                && pricing_val(&p.input_cache_read) == 0.0
                && pricing_val(&p.input_cache_write) == 0.0
        }
        None => true,
    }
}

fn or_has_input_modality(model: &OrModel, modality: &str) -> bool {
    if let Some(arch) = &model.architecture {
        if let Some(inputs) = &arch.input_modalities {
            return inputs.iter().any(|m| m.eq_ignore_ascii_case(modality));
        }
    }
    false
}

fn or_has_output_modality(model: &OrModel, modality: &str) -> bool {
    if let Some(arch) = &model.architecture {
        if let Some(outputs) = &arch.output_modalities {
            return outputs.iter().any(|m| m.eq_ignore_ascii_case(modality));
        }
        if let Some(mod_str) = &arch.modality {
            let target = format!("->{}", modality.to_lowercase());
            if mod_str.to_lowercase().contains(&target) {
                return true;
            }
        }
    }
    false
}

fn or_modality_matches(model: &OrModel, filter: &str) -> bool {
    let filter = filter.to_lowercase();
    if or_has_input_modality(model, &filter) || or_has_output_modality(model, &filter) {
        return true;
    }
    if let Some(arch) = &model.architecture {
        if let Some(modality) = &arch.modality {
            if modality.to_lowercase().contains(&filter) {
                return true;
            }
        }
    }
    false
}

fn display_or_json(model: &OrModel) {
    println!("{}", serde_json::to_string_pretty(model).unwrap());
    println!("---");
}

fn display_or_text(model: &OrModel) {
    let id = &model.id;
    let modality = model
        .architecture
        .as_ref()
        .and_then(|a| a.modality.as_deref())
        .unwrap_or("?");
    let pricing = match &model.pricing {
        Some(p) => {
            let prompt = p.prompt.as_deref().unwrap_or("0");
            let completion = p.completion.as_deref().unwrap_or("0");
            format!("p${}/c${}", prompt, completion)
        }
        None => "?".to_string(),
    };
    let ctx = model
        .context_length
        .or_else(|| model.top_provider.as_ref().and_then(|t| t.context_length))
        .map(|c| format!("{}", c))
        .unwrap_or_else(|| "?".to_string());
    let has_tools = model
        .supported_parameters
        .as_ref()
        .map(|p| p.iter().any(|s| s == "tools"))
        .unwrap_or(false);
    let has_vision = or_has_input_modality(model, "image");
    let is_free_flag = is_free(&model.pricing);
    let tag = if is_free_flag { "  FREE" } else { "" };
    let tools_tag = if has_tools { " T" } else { "  " };
    let vision_tag = if has_vision { " V" } else { "  " };

    println!(
        "{:<55} {:<20} {:<15} {:>10} tok {}{}{}",
        id, modality, pricing, ctx, tools_tag, vision_tag, tag,
    );
}

fn display_flat_json(model: &FlatModel) {
    println!("{}", serde_json::to_string_pretty(model).unwrap());
    println!("---");
}

fn display_flat_text(model: &FlatModel) {
    let id = &model.id;
    let owner = model.owner.as_deref().unwrap_or("");
    let ctx = model
        .context_length
        .map(|c| format!("{}", c))
        .unwrap_or_else(|| "?".to_string());

    println!(
        "{:<55} {:>10} tok  {}",
        id, ctx, owner,
    );
}

fn resolve_endpoint(raw: &str) -> Result<(Provider, String), String> {
    if raw.starts_with("http://") || raw.starts_with("https://") {
        // strip leading protocol for auto-detect
        let remainder = raw
            .trim_start_matches("https://")
            .trim_start_matches("http://");
        for p in &[
            Provider::OpenRouter,
            Provider::Ollama,
            Provider::OpenCode,
            Provider::NvidiaNim,
            Provider::HuggingFace,
            Provider::LmStudio,
        ] {
            let canon = p.url().trim_start_matches("https://").trim_start_matches("http://");
            if remainder.starts_with(canon) || canon.starts_with(remainder) {
                return Ok((*p, raw.to_string()));
            }
        }
        return Ok((Provider::OpenRouter, raw.to_string()));
    }

    match raw {
        "openrouter" => Ok((Provider::OpenRouter, Provider::OpenRouter.url().to_string())),
        "ollama" => Ok((Provider::Ollama, Provider::Ollama.url().to_string())),
        "opencode" => Ok((Provider::OpenCode, Provider::OpenCode.url().to_string())),
        "nvidia-nim" => Ok((Provider::NvidiaNim, Provider::NvidiaNim.url().to_string())),
        "huggingface" => Ok((Provider::HuggingFace, Provider::HuggingFace.url().to_string())),
        "lmstudio" => Ok((Provider::LmStudio, Provider::LmStudio.url().to_string())),
        other => Err(format!(
            "Unknown endpoint '{}'. Use a full URL or one of: {}",
            other,
            Provider::all().join(", "),
        )),
    }
}

fn parse_openai_compat(body: Value) -> Vec<FlatModel> {
    let data = body.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default();
    data.into_iter()
        .filter_map(|m| {
            let id = m.get("id")?.as_str()?.to_string();
            let name = m.get("name").or(m.get("id")).and_then(|v| v.as_str().map(String::from));
            let owner = m.get("owned_by").and_then(|v| v.as_str().map(String::from));
            let ctx = m
                .get("context_length")
                .or_else(|| m.pointer("/top_provider/context_length"))
                .and_then(|v| v.as_u64());
            Some(FlatModel { id, name, owner, context_length: ctx, provider: "openai".into(), raw: m })
        })
        .collect()
}

fn parse_ollama(body: Value) -> Vec<FlatModel> {
    let data = body.get("models").and_then(|d| d.as_array()).cloned().unwrap_or_default();
    data.into_iter()
        .filter_map(|m| {
            let id = m.get("name")?.as_str()?.to_string();
            let name = Some(id.clone());
            Some(FlatModel { id, name, owner: None, context_length: None, provider: "ollama".into(), raw: m })
        })
        .collect()
}

fn parse_huggingface(body: Value) -> Vec<FlatModel> {
    let data = body.as_array().cloned().unwrap_or_default();
    data.into_iter()
        .filter_map(|m| {
            let id = m.get("modelId").and_then(|v| v.as_str()).unwrap_or("?").to_string();
            let name = m.get("id").or(m.get("modelId")).and_then(|v| v.as_str().map(String::from));
            let ctx = m.get("context_length").and_then(|v| v.as_u64());
            Some(FlatModel { id, name, owner: None, context_length: ctx, provider: "huggingface".into(), raw: m })
        })
        .collect()
}

fn parse_flat(provider: Provider, body: Value) -> Vec<FlatModel> {
    match provider {
        Provider::OpenCode | Provider::NvidiaNim | Provider::LmStudio => {
            parse_openai_compat(body)
        }
        Provider::Ollama => parse_ollama(body),
        Provider::HuggingFace => parse_huggingface(body),
        Provider::OpenRouter => vec![],
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let (provider, url) = resolve_endpoint(&args.provider).unwrap_or_else(|e| {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    });

    match provider {
        Provider::OpenRouter => {
            let resp: OrResponse = reqwest::blocking::get(&url)?.json()?;
            let models = resp.data;
            let total = models.len();

            let filtered: Vec<&OrModel> = models
                .iter()
                .filter(|m| {
                    if args.tools {
                        let has_tools = m
                            .supported_parameters
                            .as_ref()
                            .map(|p| p.iter().any(|s| s == "tools"))
                            .unwrap_or(false);
                        if !has_tools {
                            return false;
                        }
                    }
                    if args.vision && !or_has_input_modality(m, "image") {
                        return false;
                    }
                    if args.multimodal {
                        if !or_has_input_modality(m, "image")
                            && !or_has_input_modality(m, "audio")
                            && !or_has_input_modality(m, "video")
                        {
                            return false;
                        }
                    }
                    if args.free && !is_free(&m.pricing) {
                        return false;
                    }
                    if args.paid && is_free(&m.pricing) {
                        return false;
                    }
                    if let Some(ref mod_filter) = args.modality {
                        if !or_modality_matches(m, mod_filter) {
                            return false;
                        }
                    }
                    if let Some(ref out_filter) = args.output {
                        if !or_has_output_modality(m, out_filter) {
                            return false;
                        }
                    }
                    true
                })
                .collect();

            if args.json {
                for m in &filtered {
                    display_or_json(m);
                }
            } else {
                println!(
                    "{:<55} {:<20} {:<15} {:>10} tok",
                    "Model ID", "Modality", "Pricing", "Context"
                );
                println!("{}", "-".repeat(110));
                for m in &filtered {
                    display_or_text(m);
                }
            }

            eprintln!("Showing {} of {} models", filtered.len(), total);
        }

        _ => {
            let body: Value = reqwest::blocking::get(&url)?.json()?;
            let models = parse_flat(provider, body);
            let total = models.len();

            if args.json {
                for m in &models {
                    display_flat_json(m);
                }
            } else {
                println!("{:<55} {:>10} tok  Owner", "Model ID", "Context");
                println!("{}", "-".repeat(80));
                for m in &models {
                    display_flat_text(m);
                }
            }

            eprintln!("Showing {} models from {}", total, provider);
        }
    }

    Ok(())
}
