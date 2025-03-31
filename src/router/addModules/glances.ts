import {frame} from "@/router/enums";
export default {
  path: "/glances",
  meta: {
    icon: "ri:links-fill",
    title: "glances",
    rank: frame
  },
  children: [
    {
      path: "/glances/index",
      name: "glances",
      meta: {
        title: "glances",
        frameSrc: "http://127.0.0.27" +
          "1:61208",
        frameLoading: false,
        keepAlive: true
      }
    }
  ]
} satisfies RouteConfigsTable;
