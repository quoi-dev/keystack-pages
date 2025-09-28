import "missing.css";
import "./index.scss";
import React from "react";
import ReactDOM from "react-dom/client";
import {AuthProvider} from "./component/AuthProvider.tsx";
import {RouterProvider} from "react-router";
import {appRouter} from "./router.tsx";

const rootEl = document.getElementById("root");
if (rootEl) {
	const root = ReactDOM.createRoot(rootEl);
	root.render(
		<React.StrictMode>
			<AuthProvider>
				<RouterProvider router={appRouter} />
			</AuthProvider>
		</React.StrictMode>
	);
}
