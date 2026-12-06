// Spendly pipelines.
//
// Two Jenkins Pipeline jobs use this file:
//   - spendly-test : branch `test` -> CI only (fmt, clippy, tests, `next build`).
//   - spendly-prod : branch `prod` -> CI + build images + deploy production.
//
// CI runs inside containers (the Jenkins image only needs the Docker CLI), the
// images are built locally and tagged with the git SHA, and a deploy keeps the
// previous SHA so a failed health check rolls back automatically.
pipeline {
    agent any

    parameters {
        string(
            name: 'DEPLOY_ENV_OVERRIDE',
            defaultValue: '',
            description: 'Set to `prod` to force a deployment from any branch. Leave blank to infer from the branch (only `prod` deploys).'
        )
    }

    options {
        timestamps()
        ansiColor('xterm')
        disableConcurrentBuilds()
        buildDiscarder(logRotator(numToKeepStr: '30'))
    }

    environment {
        SQLX_OFFLINE = 'true'
        CI_MYSQL_CONTAINER = "spendly-ci-mysql-${BUILD_NUMBER}"
        CI_NETWORK = "spendly-ci-${BUILD_NUMBER}"
        CARGO_IMAGE = 'rust:1.99-bookworm'
        NODE_IMAGE = 'node:24-bookworm-slim'
        STATE_DIR = '/opt/spendly/state'
    }

    stages {
        stage('Checkout') {
            steps {
                checkout scm
                script {
                    env.IMAGE_TAG = sh(script: 'git rev-parse HEAD', returnStdout: true).trim()
                    env.DEPLOY_ENV = resolveEnv()
                    echo "Commit ${env.IMAGE_TAG} | deploy env: ${env.DEPLOY_ENV}"
                }
            }
        }

        stage('Backend CI') {
            steps {
                sh '''
                    set -eu
                    docker rm -f "$CI_MYSQL_CONTAINER" >/dev/null 2>&1 || true
                    docker network rm "$CI_NETWORK" >/dev/null 2>&1 || true
                    docker network create "$CI_NETWORK" >/dev/null
                    docker run -d --rm --name "$CI_MYSQL_CONTAINER" \
                        --network "$CI_NETWORK" --network-alias mysql \
                        -e MYSQL_ROOT_PASSWORD=root \
                        -e MYSQL_DATABASE=spendly_ci \
                        mysql:8.4
                    for i in $(seq 1 60); do
                        docker exec "$CI_MYSQL_CONTAINER" mysqladmin ping -uroot -proot --silent >/dev/null 2>&1 && exit 0
                        sleep 2
                    done
                    echo "CI MySQL did not become ready" >&2
                    exit 1
                '''
                sh '''
                    docker run --rm \
                        --network "$CI_NETWORK" \
                        -v "$WORKSPACE":/src -w /src \
                        -v spendly-cargo-registry:/usr/local/cargo/registry \
                        -v spendly-cargo-git:/usr/local/cargo/git \
                        -e CARGO_HOME=/usr/local/cargo \
                        -e SQLX_OFFLINE=true \
                        -e DATABASE_URL=mysql://root:root@mysql:3306/spendly_ci \
                        "$CARGO_IMAGE" \
                        sh -c 'cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test --workspace'
                '''
            }
        }

        stage('Supply chain') {
            steps {
                sh '''
                    docker run --rm \
                        -v "$WORKSPACE":/src -w /src \
                        -v spendly-cargo-registry:/usr/local/cargo/registry \
                        -v spendly-cargo-git:/usr/local/cargo/git \
                        -v spendly-cargo-tools:/opt/cargo-tools \
                        -e CARGO_HOME=/usr/local/cargo \
                        -e CARGO_INSTALL_ROOT=/opt/cargo-tools \
                        -e PATH=/opt/cargo-tools/bin:/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
                        "$CARGO_IMAGE" \
                        sh -c 'command -v cargo-deny >/dev/null || cargo install cargo-deny --locked; cargo deny check'
                '''
            }
        }

        stage('Frontend CI') {
            steps {
                sh '''
                    docker run --rm \
                        -v "$WORKSPACE":/src -w /src/apps/frontend \
                        -v spendly-pnpm-store:/root/.local/share/pnpm/store \
                        "$NODE_IMAGE" \
                        sh -c 'corepack enable && corepack prepare pnpm@11.9.0 --activate && pnpm install --frozen-lockfile && pnpm lint && pnpm exec tsc --noEmit && pnpm test && pnpm build'
                '''
            }
        }

        stage('Build images') {
            when { expression { env.DEPLOY_ENV == 'prod' } }
            steps {
                script {
                    sh "docker build -t spendly-backend:${env.IMAGE_TAG} -f apps/backend/Dockerfile ."
                    sh "docker build -t spendly-frontend:${env.IMAGE_TAG} --build-arg NEXT_PUBLIC_BASE_PATH=/pro-1 --build-arg NEXT_PUBLIC_API_BASE=/pro-1-api/v1 -f apps/frontend/Dockerfile apps/frontend"
                }
            }
        }

        stage('Deploy prod') {
            when { expression { env.DEPLOY_ENV == 'prod' } }
            steps {
                script { deployProd() }
            }
        }
    }

    post {
        always {
            sh '''
                docker rm -f "$CI_MYSQL_CONTAINER" >/dev/null 2>&1 || true
                docker network rm "$CI_NETWORK" >/dev/null 2>&1 || true
            '''
        }
    }
}

def resolveEnv() {
    def override = ((params.DEPLOY_ENV_OVERRIDE ?: env.DEPLOY_ENV_OVERRIDE) ?: '').trim()
    if (override == 'prod') {
        return 'prod'
    }
    def branch = env.BRANCH_NAME ?: (env.GIT_BRANCH ?: '')
    branch = branch.replaceFirst('^origin/', '')
    return branch == 'prod' ? 'prod' : 'none'
}

def deployProd() {
    def project = 'spendly-prod'
    def composeFile = 'deploy/docker-compose.prod.yml'
    def envFile = '/opt/spendly/env/prod.env'
    def previousFile = "${env.STATE_DIR}/prod.previous"

    def previous = sh(
        script: "cat '${previousFile}' 2>/dev/null || true",
        returnStdout: true
    ).trim()

    sh """
        set -eu
        mkdir -p '${env.STATE_DIR}'
        export IMAGE_TAG='${env.IMAGE_TAG}'
        export SPENDLY_ENV_FILE='${envFile}'
        docker compose -p '${project}' -f '${composeFile}' \
            --env-file '${envFile}' up -d --no-build --remove-orphans
        # Re-resolve container IPs after recreating them (nginx caches DNS).
        docker exec spendly-edge nginx -s reload >/dev/null 2>&1 || true
    """

    def healthy = sh(
        script: """
            set +e
            for i in \$(seq 1 45); do
                docker exec ${project}-backend curl -fsS http://127.0.0.1:8080/health/db >/dev/null 2>&1 \
                  && docker exec ${project}-frontend node -e "fetch('http://127.0.0.1:3000/pro-1').then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))" \
                  && exit 0
                sleep 2
            done
            exit 1
        """,
        returnStatus: true
    ) == 0

    if (healthy) {
        sh "echo '${env.IMAGE_TAG}' > '${previousFile}'"
        echo "Deployed ${env.IMAGE_TAG} to production."
        return
    }

    if (previous) {
        echo "Health check failed; rolling production back to ${previous}."
        sh """
            set -eu
            export IMAGE_TAG='${previous}'
            export SPENDLY_ENV_FILE='${envFile}'
            docker compose -p '${project}' -f '${composeFile}' \
                --env-file '${envFile}' up -d --no-build --remove-orphans
            docker exec spendly-edge nginx -s reload >/dev/null 2>&1 || true
        """
    }
    error "Production deploy failed its health check."
}
