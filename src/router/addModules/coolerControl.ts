import {coolerControl} from "@/router/enums";
export default {
  path: "/coolerControl",
  meta: {
    icon: "ri:links-fill",
    title: "coolerControl",
    rank: coolerControl
  },
  children: [
    {
      path: "/coolerControl/index",
      name: "coolerControl",
      meta: {
        title: "coolerControl",
        frameSrc: "http://127.0.0.1:11987",
        frameLoading: false,
        keepAlive: false
      }
    }
  ]
} satisfies RouteConfigsTable;
