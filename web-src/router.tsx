import {createBrowserRouter} from "react-router";
import {App} from "./component/App.tsx";
import {Dashboard} from "./component/Dashboard.tsx";
import {MyUserDetails} from "./component/MyUserDetails.tsx";
import {SiteList} from "./component/SiteList.tsx";
import {SiteDetails} from "./component/SiteDetails.tsx";
import {PageList} from "./component/PageList.tsx";
import {PageDetails} from "./component/PageDetails.tsx";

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
				path: "/site/:siteUuid",
				element: <SiteDetails />
			},
			{
				path: "/site/:siteUuid/pages",
				element: <PageList />
			},
			{
				path: "/site/:siteUuid/page/create",
				element: <PageDetails />
			},
			{
				path: "/site/:siteUuid/page/:uuid",
				element: <PageDetails />
			}
		]
	}
]);
