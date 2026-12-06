export type Role = "user" | "super_admin"

export type User = {
  id: string
  email: string
  role: Role
  active: boolean
}

export type Session = {
  access_token: string
  token_type: "Bearer"
  expires_in: number
  csrf_token: string
  user: User
}

export type Credentials = {
  email: string
  password: string
}

export type ChangePasswordInput = {
  currentPassword: string
  newPassword: string
}
