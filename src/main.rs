use clap::Parser;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct ApiResponse {
    data: Vec<Model>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Model {
    id: String,
    name: Option<String>,
    description: Option<String>,
    architecture: Option<Architecture>,
    pricing: Option<Pricing>,
    #[serde(rename = "supported_parameters")]
    supported_parameters: Option<Vec<String>>,
    #[serde(rename = "top_provider")]
    top_provider: Option<TopProvider>,
    #[serde(rename = "context_length")]
    context_length: Option<u64>,
}

#[derive(Debug, Deserialize, Serialize)]
struct Architecture {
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
struct Pricing {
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
struct TopProvider {
    #[serde(rename = "context_length")]
    context_length: Option<u64>,
    #[serde(rename = "max_completion_tokens")]
    max_completion_tokens: Option<u64>,
    #[serde(rename = "is_moderated")]
    is_moderated: Option<bool>,
}

#[derive(Parser, Debug)]
#[command(name = "openrouter-models", about = "List and filter OpenRouter models")]
struct Args {
    #[arg(long, help = "Filter by modality (e.g. text, image, audio, video)")]
    modality: Option<String>,

    #[arg(long, help = "Show only free models")]
    free: bool,

    #[arg(long, help = "Show only paid models")]
    paid: bool,

    #[arg(long, help = "Show only models with tool/function calling support")]
    tools: bool,

    #[arg(long, help = "Show only models with vision support (image input)")]
    vision: bool,

    #[arg(long, help = "Show only multimodal models")]
    multimodal: bool,

    #[arg(long, help = "Filter by output modality (e.g. text, image, audio)")]
    output: Option<String>,

    #[arg(short, long, help = "Output as pretty JSON")]
    json: bool,

    #[arg(long, default_value = "https://openrouter.ai/api/v1/models")]
    api_url: String,
}

fn pricing_val(s: &Option<String>) -> f64 {
    s.as_deref().unwrap_or("0").parse::<f64>().unwrap_or(0.0)
}

fn is_free(pricing: &Option<Pricing>) -> bool {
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

fn has_input_modality(model: &Model, modality: &str) -> bool {
    if let Some(arch) = &model.architecture {
        if let Some(inputs) = &arch.input_modalities {
            return inputs.iter().any(|m| m.eq_ignore_ascii_case(modality));
        }
    }
    false
}

fn has_output_modality(model: &Model, modality: &str) -> bool {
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

fn modality_matches_any(model: &Model, filter: &str) -> bool {
    let filter = filter.to_lowercase();
    if has_input_modality(model, &filter) || has_output_modality(model, &filter) {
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

fn display_model_json(model: &Model) {
    println!("{}", serde_json::to_string_pretty(model).unwrap());
    println!("---");
}

fn display_model_text(model: &Model) {
    let name = model.name.as_deref().unwrap_or(&model.id);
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
        .or_else(|| {
            model
                .top_provider
                .as_ref()
                .and_then(|t| t.context_length)
        })
        .map(|c| format!("{}", c))
        .unwrap_or_else(|| "?".to_string());
    let has_tools = model
        .supported_parameters
        .as_ref()
        .map(|p| p.iter().any(|s| s == "tools"))
        .unwrap_or(false);
    let has_vision = has_input_modality(model, "image");
    let is_free_flag = is_free(&model.pricing);
    let tag = if is_free_flag {
        " FREE"
    } else {
        ""
    };

    let tools_tag = if has_tools { " T" } else { "  " };
    let vision_tag = if has_vision { " V" } else { "  " };

    println!(
        "{:<45} {:<30} {:<20} {:>10} tok {}{}{}",
        name, modality, pricing, ctx, tools_tag, vision_tag, tag,
    );
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let resp: ApiResponse = reqwest::blocking::get(&args.api_url)?.json()?;

    let models = resp.data;
    let total = models.len();

    let filtered: Vec<&Model> = models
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
            if args.vision {
                if !has_input_modality(m, "image") {
                    return false;
                }
            }
            if args.multimodal {
                if !has_input_modality(m, "image") && !has_input_modality(m, "audio") && !has_input_modality(m, "video") {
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
                if !modality_matches_any(m, mod_filter) {
                    return false;
                }
            }
            if let Some(ref out_filter) = args.output {
                if !has_output_modality(m, out_filter) {
                    return false;
                }
            }
            true
        })
        .collect();

    if args.json {
        for m in &filtered {
            display_model_json(m);
        }
    } else {
        println!(
            "{:<45} {:<30} {:<20} {:>10} tok",
            "Model", "Modality", "Pricing", "Context"
        );
        println!("{}", "-".repeat(115));
        for m in &filtered {
            display_model_text(m);
        }
    }

    eprintln!("Showing {} of {} models", filtered.len(), total);

    Ok(())
}
