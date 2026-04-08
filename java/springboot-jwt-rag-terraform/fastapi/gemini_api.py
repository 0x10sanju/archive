from google import genai
from dotenv import load_dotenv
from os import getenv

# 5

load_dotenv()

client = genai.Client(
    api_key = getenv("GEMINI_API_KEY")
)

def geminiAPI(request: str) -> str:
    response = client.models.generate_content(
        model="gemini-2.5-flash-lite",
        contents=request,
    )

    return response.text