// Spendly pipelines for the shared EC2 Jenkins (host service).
//
// Two Pipeline jobs use this file (same pattern as the existing `pmng` job):
//   - spendly-test : branch `*/test` -> CI + deploy of the test environment.
//   - spendly-prod : branch `*/prod` -> CI + deploy of production.
//
// CI runs in containers (the host Jenkins has no Rust/Node toolchains).
// Each environment is a Jenkins *Secret file* credential named
// `spendly-<env>-env` (fileName `.env`), passed to compose with --env-file.
// Test is served under /test/pro-1 (+ /test/pro-1-api); prod under /pro-1.
pipeline {
    agent any

    parameters {
        string(
            name: 'DEPLOY_ENV_OVERRIDE',
            defaultValue: '',
            description: 'Set to `test` or `prod` to force a deployment from any branch. Leave blank to infer from the branch.'
        )
        booleanParam(
            name: 'FULL_TEST_SUITE',
            defaultValue: false,
            description: 'Run the complete backend integration suite (slower). Off = unit tests + one smoke integration test per feature.'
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
    }

    stages {
        stage('Checkout') {
            steps {
                checkout scm
                script {
                    env.GIT_SHORT = sh(script: 'git rev-parse --short HEAD', returnStdout: true).trim()
                    env.DEPLOY_ENV = resolveEnv()
                    env.FULL_TEST_SUITE = params.FULL_TEST_SUITE ? 'true' : 'false'
                    if (env.DEPLOY_ENV == 'test') {
                        env.COMPOSE_PROJECT = 'spendly-test'
                        env.COMPOSE_FILE = 'deploy/docker-compose.test.yml'
                        env.HOST_API_PORT = '8084'
                        env.HOST_WEB_PORT = '3004'
                        env.BASE_PATH = '/test/pro-1'
                    } else if (env.DEPLOY_ENV == 'prod') {
                        env.COMPOSE_PROJECT = 'spendly-prod'
                        env.COMPOSE_FILE = 'deploy/docker-compose.prod.yml'
                        env.HOST_API_PORT = '8081'
                        env.HOST_WEB_PORT = '3001'
                        env.BASE_PATH = '/pro-1'
                    }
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
                        -e FULL_TEST_SUITE="$FULL_TEST_SUITE" \
                        -e DATABASE_URL=mysql://root:root@mysql:3306/spendly_ci \
                        "$CARGO_IMAGE" \
                        sh -c '
                            set -eu
                            cargo fmt --check
                            cargo clippy --all-targets -- -D warnings
                            if [ "$FULL_TEST_SUITE" = "true" ]; then
                                cargo test --workspace
                                exit 0
                            fi
                            cargo test --workspace --lib
                            cargo test --test features -- unit
                            for t in \
                                auth::integration::service_test::given_existing_email_when_register_then_email_taken \
                                transactions::integration::http_test::given_owner_when_creating_income_expense_and_transfer_then_rows_are_server_owned \
                                transactions::integration::http_test::given_foreign_owner_when_reading_or_mutating_then_404_and_no_leak \
                                goals::integration::service_test::given_goal_and_contributions_when_listed_then_progress_and_pace \
                                capture::integration::service_test::given_an_image_when_extracted_and_committed_then_capture_transaction \
                                companion::integration::service_test::given_a_goal_proposal_when_sent_then_messages_persist_and_proposal_validates \
                                imports::integration::http_test::given_multipart_upload_when_valid_then_201_preview_and_detail \
                                prices::integration::http_test::given_cmc_and_coingecko_fail_fx_when_refreshing_then_frankfurter_row_is_written \
                                dashboards::integration::http_test::given_income_real_non_real_and_transfer_when_dashboard_then_classification_matches \
                                investments::integration::http_test::given_owner_a_creates_buy_when_owner_b_lists_then_rows_are_isolated \
                                catalogs::integration::http_test::given_catalogs_in_use_when_deleting_then_conflict_and_rows_remain
                            do
                                cargo test --test features -- "$t" --exact
                            done
                        '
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

        stage('Deploy') {
            when { expression { env.DEPLOY_ENV == 'prod' || env.DEPLOY_ENV == 'test' } }
            steps {
                withCredentials([file(credentialsId: "spendly-${env.DEPLOY_ENV}-env", variable: 'ENV_FILE')]) {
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
                            curl -fsS "http://127.0.0.1:$HOST_API_PORT/health/db" >/dev/null 2>&1 \
                              && curl -fsS "http://127.0.0.1:$HOST_WEB_PORT$BASE_PATH/manifest.webmanifest" >/dev/null 2>&1 \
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
    if (override in ['test', 'prod']) {
        return override
    }
    def branch = env.BRANCH_NAME ?: (env.GIT_BRANCH ?: '')
    branch = branch.replaceFirst('^origin/', '')
    if (branch == 'prod') { return 'prod' }
    if (branch == 'test') { return 'test' }
    return 'none'
}
