FROM eclipse-temurin:25

EXPOSE 8081

WORKDIR /app

COPY target/springboot-application.jar .

ENTRYPOINT ["java", "-jar", "springboot-application.jar"]
