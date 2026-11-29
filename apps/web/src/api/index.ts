import { ApiClient } from './client'

export { ApiError, NetworkError } from './client'

/** The application's single transport. */
export const api = new ApiClient()
