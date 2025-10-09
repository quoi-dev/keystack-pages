import "./index.scss";
import React from "react";
import ReactDOM from "react-dom/client";
import {AuthProvider} from "./component/AuthProvider.tsx";
import {RouterProvider} from "react-router";
import {appRouter} from "./router.tsx";
import {SharedDataProvider} from "./component/SharedDataProvider.tsx";

const rootEl = document.getElementById("root");
if (rootEl) {
	const root = ReactDOM.createRoot(rootEl);
	root.render(
		<React.StrictMode>
			<AuthProvider>
				<SharedDataProvider>
					<RouterProvider router={appRouter} />
				</SharedDataProvider>
			</AuthProvider>
		</React.StrictMode>
	);
}
