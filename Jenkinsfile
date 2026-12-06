// Spendly pipelines for the shared EC2 Jenkins (host service).
//
// Two Pipeline jobs use this file (same pattern as the existing `pmng` job):
//   - spendly-test : branch `*/test` -> CI only (fmt, clippy, tests, next build).
//   - spendly-prod : branch `*/prod` -> CI + docker compose build/deploy.
//
// CI runs in containers (the host Jenkins has no Rust/Node toolchains).
// The prod environment is a Jenkins *Secret file* credential named
// `spendly-prod-env` (fileName `.env`), passed to compose with --env-file.
pipeline {
    agent any

    parameters {
        string(
            name: 'DEPLOY_ENV_OVERRIDE',
            defaultValue: '',
            description: 'Set to `prod` to force a deployment from any branch. Leave blank to infer from the branch.'
        )
    }

    options {
        timestamps()
        disableConcurrentBuilds()
        buildDiscarder(logRotator(numToKeepStr: '20'))
    }

    environment {
        SQLX_OFFLINE = 'true'
        CI_MYSQL_CONTAINER = "spendly-ci-mysql-${BUILD_NUMBER}"
        CI_NETWORK = "spendly-ci-${BUILD_NUMBER}"
        CARGO_IMAGE = 'rust:1.99-bookworm'
        NODE_IMAGE = 'node:24-bookworm-slim'
        COMPOSE_PROJECT = 'spendly'
        COMPOSE_FILE = 'deploy/docker-compose.prod.yml'
    }

    stages {
        stage('Checkout') {
            steps {
                checkout scm
                script {
                    env.GIT_SHORT = sh(script: 'git rev-parse --short HEAD', returnStdout: true).trim()
                    env.DEPLOY_ENV = resolveEnv()
                    echo "Commit ${env.GIT_SHORT} | deploy env: ${env.DEPLOY_ENV}"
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
                        mysql:8.0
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
                        sh -c 'corepack enable && corepack prepare pnpm@11.9.0 --activate && pnpm install --frozen-lockfile && pnpm lint && pnpm exec next typegen && pnpm exec tsc --noEmit && pnpm test && pnpm build'
                '''
            }
        }

        stage('Deploy prod') {
            when { expression { env.DEPLOY_ENV == 'prod' } }
            steps {
                withCredentials([file(credentialsId: 'spendly-prod-env', variable: 'ENV_FILE')]) {
                    sh '''
                        set -eu
                        docker compose -p "$COMPOSE_PROJECT" -f "$COMPOSE_FILE" --env-file "$ENV_FILE" down --remove-orphans || true
                        docker compose -p "$COMPOSE_PROJECT" -f "$COMPOSE_FILE" --env-file "$ENV_FILE" build
                        docker compose -p "$COMPOSE_PROJECT" -f "$COMPOSE_FILE" --env-file "$ENV_FILE" up -d --force-recreate
                        docker compose -p "$COMPOSE_PROJECT" -f "$COMPOSE_FILE" --env-file "$ENV_FILE" ps
                    '''
                    sh '''
                        set +e
                        for i in $(seq 1 45); do
                            curl -fsS http://127.0.0.1:8081/health/db >/dev/null 2>&1 \
                              && curl -fsS http://127.0.0.1:3001/pro-1/manifest.webmanifest >/dev/null 2>&1 \
                              && exit 0
                            sleep 2
                        done
                        echo "Spendly did not become healthy" >&2
                        docker compose -p "$COMPOSE_PROJECT" -f "$COMPOSE_FILE" --env-file "$ENV_FILE" logs --tail=80
                        exit 1
                    '''
                }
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
