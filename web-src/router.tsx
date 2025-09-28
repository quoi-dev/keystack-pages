import {createBrowserRouter} from "react-router";
import {App} from "./component/App.tsx";
import {Dashboard} from "./component/Dashboard.tsx";
import {MyUserDetails} from "./component/MyUserDetails.tsx";
import {SiteList} from "./component/SiteList.tsx";
import {SiteDetails} from "./component/SiteDetails.tsx";

export const appRouter = createBrowserRouter([
	{
		element: <App />,
		children: [
			{
				path: "/",
				element: <Dashboard />
			},
			{
				path: "/my-user-details",
				element: <MyUserDetails />
			},
			{
				path: "/sites",
				element: <SiteList />
			},
			{
				path: "/site/create",
				element: <SiteDetails />
			},
			{
				path: "/site/:uuid",
				element: <SiteDetails />
			}
		]
	}
]);
