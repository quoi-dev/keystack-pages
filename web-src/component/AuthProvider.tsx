import React, {
	createContext,
	type PropsWithChildren,
	useCallback,
	useContext,
	useEffect,
	useMemo,
	useState
} from "react";
import * as api from "../client";
import {ErrorAlert} from "./ErrorAlert.tsx";
import {client} from "../client/client.gen.ts";

export const OAUTH_REFRESH_TOKEN_KEY = "keystack-oauth-refresh-token";
export const OAUTH_ACCESS_TOKEN_KEY = "keystack-oauth-access-token";
const OAUTH_CODE_VERIFIER_KEY = "keystack-oauth-code-verifier";
const OAUTH_STATE_KEY = "keystack-oauth-state";

interface OAuthTokenResp {
	access_token: string;
	refresh_token?: string;
}

export type LogoutFunction = () => void;

interface AuthContextData {
	user: api.UserDetails | null;
	logout: LogoutFunction;
}

const AuthContext = createContext<AuthContextData>({
	user: null,
	logout: () => {}
});

const getOAuthContext = async (): Promise<api.OAuthContext> => {
	let meta = document.querySelector("meta[name=oauth-ctx]") as HTMLMetaElement | null;
	if (meta) {
		try {
			return JSON.parse(meta.content);
		} catch (e) {}
	}
	const res = await api.getOAuthContext();
	if (res.error) {
		throw new Error(res.error.error ?? `Error ${res.response.status}`);
	}
	if (!meta) {
		meta = document.createElement("meta");
		meta.name = "oauth-ctx";
		document.head.appendChild(meta);
	}
	meta.content = JSON.stringify(res.data);
	return res.data;
};

const base64UrlEncode = (buffer: ArrayBuffer | Uint8Array): string => {
	const bytes = buffer instanceof Uint8Array ? buffer : new Uint8Array(buffer);
	let str = "";
	for (const byte of bytes) {
		str += String.fromCharCode(byte);
	}
	return btoa(str).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
};

const generateCodeVerifier = (): string => {
	const bytes = new Uint8Array(32);
	crypto.getRandomValues(bytes);
	return base64UrlEncode(bytes);
};

const createCodeChallenge = async (codeVerifier: string): Promise<string> => {
	const data = new TextEncoder().encode(codeVerifier);
	const digest = await crypto.subtle.digest("SHA-256", data);
	return base64UrlEncode(digest);
};

const buildAuthorizeUrl = (
	ctx: api.OAuthContext,
	redirectUri: string,
	codeChallenge: string,
	state: string
): string => {
	const url = new URL(ctx.authorize_url, location.origin);
	url.searchParams.set("response_type", "code");
	url.searchParams.set("client_id", ctx.client_id);
	url.searchParams.set("redirect_uri", redirectUri);
	url.searchParams.set("code_challenge_method", "S256");
	url.searchParams.set("code_challenge", codeChallenge);
	url.searchParams.set("state", state);
	return url.toString();
};

let curAuthorizationCode: string | null = null;
let curExchangeAuthorizationCode: Promise<OAuthTokenResp> | null = null;

const exchangeAuthorizationCode = (
	ctx: api.OAuthContext,
	code: string,
	redirectUri: string,
	codeVerifier: string
): Promise<OAuthTokenResp> => {
	if (curAuthorizationCode === code && curExchangeAuthorizationCode !== null) {
		return curExchangeAuthorizationCode;
	}
	curAuthorizationCode = code;
	curExchangeAuthorizationCode = (async () => {
		try {
			const params = new URLSearchParams([
				["grant_type", "authorization_code"],
				["code", code],
				["client_id", ctx.client_id],
				["redirect_uri", redirectUri],
				["code_verifier", codeVerifier]
			]);
			const res = await fetch(ctx.token_endpoint_url, {
				method: "POST",
				headers: {"Content-Type": "application/x-www-form-urlencoded"},
				body: params.toString()
			});
			const payload = await res.json();
			if (!res.ok) {
				throw new Error(payload.error_description ?? payload.error ?? `Error ${res.status}`);
			}
			return payload as OAuthTokenResp;
		} finally {
			curAuthorizationCode = null;
			curExchangeAuthorizationCode = null;
		}
	})();
	return curExchangeAuthorizationCode;
};

let curExchangeRefreshToken: Promise<OAuthTokenResp | null> | null = null;
const exchangeRefreshToken = (ctx: api.OAuthContext, refreshToken: string): Promise<OAuthTokenResp | null> => {
	if (curExchangeRefreshToken !== null) {
		return curExchangeRefreshToken;
	}
	curExchangeRefreshToken = (async () => {
		try {
			const res = await fetch(ctx.token_endpoint_url, {
				method: "POST",
				headers: {"Content-Type": "application/x-www-form-urlencoded"},
				body: new URLSearchParams([
					["grant_type", "refresh_token"],
					["refresh_token", refreshToken],
					["client_id", ctx.client_id]
				]).toString()
			});
			const payload = await res.json();
			if (res.status === 400 || res.status === 401) {
				return null;
			}
			if (!res.ok) {
				throw new Error(payload.error_description ?? payload.error ?? `Error ${res.status}`);
			}
			return payload as OAuthTokenResp;
		} finally {
			curExchangeRefreshToken = null;
		}
	})();
	return curExchangeRefreshToken;
};

export const AuthProvider: React.FC<PropsWithChildren> = ({children}) => {
	const [ready, setReady] = useState(false);
	const [user, setUser] = useState<api.UserDetails | null>(null);
	const [error, setError] = useState<string | null>(null);
	const [loginCount, setLoginCount] = useState(0);

	const logout = useCallback(() => {
		localStorage.removeItem(OAUTH_ACCESS_TOKEN_KEY);
		localStorage.removeItem(OAUTH_REFRESH_TOKEN_KEY);
		sessionStorage.removeItem(OAUTH_CODE_VERIFIER_KEY);
		setUser(null);
		setError(null);
		setLoginCount(x => x + 1);
	}, []);

	useEffect(() => {
		const id = client.interceptors.response.use(async (response, request, options) => {
			if (response.status !== 401) return response;
			const refreshToken = localStorage.getItem(OAUTH_REFRESH_TOKEN_KEY);
			if (refreshToken === null) {
				logout();
				return response;
			}
			const oauthCtx = await getOAuthContext();
			const res = await exchangeRefreshToken(oauthCtx, refreshToken);
			if (res === null) {
				logout();
				return response;
			}
			if (res.refresh_token) {
				localStorage.setItem(OAUTH_REFRESH_TOKEN_KEY, res.refresh_token);
			} else {
				localStorage.removeItem(OAUTH_REFRESH_TOKEN_KEY);
			}
			localStorage.setItem(OAUTH_ACCESS_TOKEN_KEY, res.access_token);
			client.setConfig({auth: res.access_token});
			const retryRequest = new Request(request, {
				body: options.bodySerializer ? options.bodySerializer(options.body as any) : options.body,
				signal: options.signal
			});
			retryRequest.headers.set("Authorization", "Bearer " + res.access_token);
			return await (options.fetch ?? fetch)(retryRequest);
		});
		return () => client.interceptors.response.eject(id);
	}, [logout]);

	useEffect(() => {
		(async () => {
			try {
				let accessToken = localStorage.getItem(OAUTH_ACCESS_TOKEN_KEY);
				if (accessToken === null) {
					setReady(false);
					setError(null);
					const oauthCtx = await getOAuthContext();
					const url = new URL(window.location.href);
					const code = url.searchParams.get("code");
					const state = url.searchParams.get("state");
					url.hash = "";
					if (code === null) {
						const error = url.searchParams.get("error");
						if (error !== null) {
							setError(url.searchParams.get("error_description") ?? error);
							url.searchParams.delete("error");
							url.searchParams.delete("error_description");
							url.searchParams.delete("error_uri");
							history.replaceState(null, "", url.toString());
							return;
						}
						const codeVerifier = generateCodeVerifier();
						sessionStorage.setItem(OAUTH_CODE_VERIFIER_KEY, codeVerifier);
						const codeChallenge = await createCodeChallenge(codeVerifier);
						const state = generateCodeVerifier();
						sessionStorage.setItem(OAUTH_STATE_KEY, state);
						window.location.href = buildAuthorizeUrl(oauthCtx, url.toString(), codeChallenge, state);
						return;
					} else {
						const storedState = sessionStorage.getItem(OAUTH_STATE_KEY);
						if (storedState === null) {
							throw new Error("Missing stored OAuth state");
						}
						if (state !== storedState) {
							throw new Error("Invalid OAuth state");
						}
						const codeVerifier = sessionStorage.getItem(OAUTH_CODE_VERIFIER_KEY);
						if (codeVerifier === null) {
							throw new Error("Missing stored PKCE code verifier");
						}
						url.searchParams.delete("code");
						url.searchParams.delete("state");
						const res = await exchangeAuthorizationCode(oauthCtx, code, url.toString(), codeVerifier);
						sessionStorage.removeItem(OAUTH_CODE_VERIFIER_KEY);
						sessionStorage.removeItem(OAUTH_STATE_KEY);
						accessToken = res.access_token;
						localStorage.setItem(OAUTH_ACCESS_TOKEN_KEY, res.access_token);
						if (res.refresh_token !== undefined) {
							localStorage.setItem(OAUTH_REFRESH_TOKEN_KEY, res.refresh_token);
						}
						history.replaceState(null, "", url.toString());
					}
				}
				client.setConfig({auth: accessToken});
				const res = await api.getMyDetails();
				if (res.error) {
					setError(res.error.error ?? `Error ${res.response.status}`);
					return;
				}
				setUser(res.data);
			} catch (err: any) {
				setError(err.message ?? err.toString());
			} finally {
				setReady(true);
			}
		})();
	}, [loginCount]);

	useEffect(() => {
		const handler = (evt: StorageEvent) => {
			if (evt.storageArea === localStorage && evt.key === OAUTH_ACCESS_TOKEN_KEY) {
				setLoginCount(x => x + 1);
			}
		};
		window.addEventListener("storage", handler);
		return () => window.removeEventListener("storage", handler);
	}, []);

	const ctx = useMemo<AuthContextData>(
		() => ({
			user,
			logout
		}),
		[user]
	);

	return (
		<AuthContext.Provider value={ctx}>
			{ready &&
				(user ? (
					children
				) : (
					<main className="container">
						<ErrorAlert error={error} />
					</main>
				))}
		</AuthContext.Provider>
	);
};

export const useAuth = (): api.UserDetails => {
	const user = useContext(AuthContext).user;
	if (!user) {
		throw new Error("Unauthorized");
	}
	return user;
};

export const useLogout = (): LogoutFunction => {
	return useContext(AuthContext).logout;
};
