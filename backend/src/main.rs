use axum::{extract::Path, routing::get, Router, Json};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Serialize, Deserialize)]
struct Model { id: String, name: String, category: String, description: String, icon: String }

#[derive(Serialize, Deserialize)]
struct ModelDetail { id: String, name: String, category: String, description: String, icon: String, content: String }

async fn health() -> &'static str { "OK" }
async fn root() -> &'static str { "Untools API - Mental models & thinking tools" }

async fn list_models() -> Vec<Model> {
    vec![
        Model { id: "first-principles".into(), name: "First Principles".into(), category: "Reasoning".into(), description: "Break down complex problems into fundamental truths".into(), icon: "🔬".into() },
        Model { id: "second-order".into(), name: "Second-Order Thinking".into(), category: "Decision Making".into(), description: "Think beyond immediate consequences".into(), icon: "🎯".into() },
        Model { id: "inversion".into(), name: "Inversion".into(), category: "Problem Solving".into(), description: "Think backwards from desired outcome".into(), icon: "🔄".into() },
        Model { id: "pareto".into(), name: "Pareto Principle".into(), category: "Prioritization".into(), description: "80/20 rule - focus on the vital few".into(), icon: "📊".into() },
        Model { id: "owen".into(), name: "OODA Loop".into(), category: "Decision Making".into(), description: "Observe, Orient, Decide, Act cycle".into(), icon: "🔁".into() },
        Model { id: "hanlon".into(), name: "Hanlon's Razor".into(), category: "Reasoning".into(), description: "Never attribute to malice what can be explained by incompetence".into(), icon: "🗡️".into() },
        Model { id: "circles".into(), name: "Circles of Competence".into(), category: "Self-Awareness".into(), description: "Know what you know and don't know".into(), icon: "⭕".into() },
        Model { id: "map".into(), name: "Map is Not the Territory".into(), category: "Reasoning".into(), description: "Models are simplifications of reality".into(), icon: "🗺️".into() },
        Model { id: "feedback".into(), name: "Feedback Loops".into(), category: "Systems".into(), description: "Reinforcing and balancing cycles".into(), icon: "🔁".into() },
        Model { id: "margin".into(), name: "Margin of Safety".into(), category: "Risk Management".into(), description: "Build buffers for uncertainty".into(), icon: "🛡️".into() },
    ]
}

async fn get_model(Path(id): Path<String>) -> Json<Option<ModelDetail>> {
    let content = match id.as_str() {
        "first-principles" => "## First Principles Thinking\n\nA problem-solving approach that involves breaking down complex problems into their most basic, fundamental parts.\n\n### How to Apply\n1. Identify your assumption\n2. Break it down to fundamental truths\n3. Create new solutions from scratch\n\n### Example\nInstead of asking 'How do I make a better car?', ask 'What is the fundamental purpose of transportation?'",
        "inversion" => "## Inversion\n\nInstead of figuring out how to achieve success, figure out what would cause failure and avoid those things.\n\n### How to Apply\n1. Define what failure looks like\n2. List everything that could cause that failure\n3. Avoid those things\n\n### Example\nInstead of 'How do I stay healthy?', ask 'What makes people unhealthy?'",
        "pareto" => "## Pareto Principle (80/20 Rule)\n\nRoughly 80% of outcomes come from 20% of causes.\n\n### How to Apply\n1. Identify the 20% of inputs that give 80% of outputs\n2. Focus your energy on those\n3. Eliminate or delegate the rest\n\n### Example\n20% of features provide 80% of value",
        _ => "## Mental Model\n\nThis model is being documented. Check back soon for the full guide.",
    };
    let models = list_models().await;
    let model = models.into_iter().find(|m| m.id == id)?;
    Json(Some(ModelDetail { id: model.id, name: model.name, category: model.category, description: model.description, icon: model.icon, content: content.into() }))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::init();
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/models", get(list_models))
        .route("/models/:id", get(get_model));
    let addr = SocketAddr::from(([0, 0, 0, 0], 3001));
    println!("Untools running on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}
