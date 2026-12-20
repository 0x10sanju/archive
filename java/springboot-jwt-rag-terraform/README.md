# Spring Boot + FastAPI RAG Chatbot

A Retrieval-Augmented Generation chatbot using Spring Boot, FastAPI, BGE-small-en-v1.5 for embeddings, Gemini as the LLM, and PostgreSQL with pgvector for vector storage.

## How it works

There's no UI except for a health check endpoint, tests are done using Postman.

Send your request to Spring Boot at `POST http://localhost:8080/api/chatbot` with:

```json
{
  "request": "your request here"
}
```

Spring Boot is the orchestration layer. It takes your request, asks FastAPI to vectorize it using BGE embeddings, then runs a similarity search in pgvector. If relevant context is found, it gets sent along with the request to FastAPI. If not, just the request goes through.

FastAPI handles all the ML.

Unlike the local inference version, this one calls the Gemini API for inference.

## Authentication

Before hitting the chatbot endpoint, get a JWT token from `POST http://localhost:8080/auth/login/jwt` with:

```json
{
  "username": "your username",
  "password": "your password"
}
```

Then include it in your requests as `Authorization: Bearer <token>`. All other endpoints are protected.

## Stack

* Spring Boot
* FastAPI
* Gemini API
* BGE-small-en-v1.5
* PostgreSQL + pgvector
* Docker Compose

## Running it

Make sure Docker is running, then:

```bash
docker compose up --build
```

The chatbot will be available at:
`http://localhost:8080/api/chatbot`

---

## Environment Setup

Before running the project, you need to configure environment variables.

### 1. Create `.env`

```bash
cp .env.example .env
```

Place the `.env` file in the root directory (same level as `docker-compose.yaml`).

---

### 2. Fill in the values

```bash
SPRING_DATASOURCE_URL=
SPRING_DATASOURCE_USERNAME=
SPRING_DATASOURCE_PASSWORD=

POSTGRES_USER=
POSTGRES_PASSWORD=
POSTGRES_DB=

ADMIN_USERNAME=
ADMIN_PASSWORD=
ADMIN_EMAIL=

JWT_SECRET_KEY=

# Python
DATABASE_HOST=
DATABASE_USER=
DATABASE_PASSWORD=
DATABASE_DB=
DATABASE_PORT=

FASTAPI_HOST=
FASTAPI_CHATBOT_ENDPOINT=

# BAAI/bge-small-en-v1.5
BGE_SMALL_EN_V1_5=

GEMINI_API_KEY=
```

---

### 3. Run

```bash
docker compose up --build
```

---

**The above API usage is based on local testing (non-Docker setup).**