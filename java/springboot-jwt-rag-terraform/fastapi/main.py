from fastapi import FastAPI
from dto.chatbot_request import ChatbotRequest
from embedding_model import EmbeddingModel
from gemini_api import geminiAPI
from database.postgresql_connection import response_from_db

# 1

app = FastAPI()

@app.get("/system/fastapi")
def status() -> str:
    return "active"

@app.post("/api/chatbot")
def embed(chatbot_request: ChatbotRequest) -> str:

    response_from_embedding_model = EmbeddingModel(chatbot_request.request.strip())

    content = response_from_db(response_from_embedding_model)

    if not content:
        return geminiAPI(f"You are Lightning AI, an AI assistant. You were created by the Lightning AI team. You are NOT made by Google, Anthropic, or OpenAI. Never mention Google or any other company. Answer this question: {chatbot_request.request.strip()}")
    
    request_for_gemini_api = f"You are Lightning AI, an AI assistant. You were created by the Lightning AI team. You are NOT made by Google, Anthropic, or OpenAI. Never mention Google or any other company. Answer this question: {chatbot_request.request.strip()}\nContext: {"\n".join(content)}\n"

    return geminiAPI(request_for_gemini_api)
