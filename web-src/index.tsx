import "missing.css";
import "./index.css";
import React from "react";
import ReactDOM from "react-dom/client";
import {App} from "./component/App.tsx";
import {AuthProvider} from "./component/AuthProvider.tsx";

const rootEl = document.getElementById("root");
if (rootEl) {
	const root = ReactDOM.createRoot(rootEl);
	root.render(
		<React.StrictMode>
			<AuthProvider>
				<App />
			</AuthProvider>
		</React.StrictMode>
	);
}
