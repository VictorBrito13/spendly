pipeline {
    agent any

    options {
        timestamps()
        ansiColor('xterm')
    }

    stages {
        stage('Checkout') {
            steps {
                checkout scm
            }
        }

        stage('Backend CI') {
            steps {
                sh 'cargo fmt --check'
                sh 'cargo clippy --all-targets -- -D warnings'
                sh 'cargo test --workspace'
                sh 'cargo deny check'
            }
        }

        stage('Frontend CI') {
            steps {
                dir('apps/frontend') {
                    sh 'pnpm install --frozen-lockfile'
                    sh 'pnpm lint'
                    sh 'pnpm exec tsc --noEmit'
                    sh 'pnpm build'
                }
            }
        }

        // Deploy stages land with the infra work (docs/provision.md §7.4).
        stage('Deploy test') {
            when { branch 'test' }
            steps {
                echo 'TODO: deploy the test environment'
            }
        }

        stage('Deploy prod') {
            when { branch 'prod' }
            steps {
                echo 'TODO: deploy production'
            }
        }
    }
}
