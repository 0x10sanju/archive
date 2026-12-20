from pydantic import BaseModel

# 2

class ChatbotRequest(BaseModel):
    request: str