import { frame } from "@/router/enums";

export default {
  path: "/glances",
  redirect: "/glances/index",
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
        frameSrc: "http://localhost:61208/",
        keepAlive: true,
      }
    }
  ]
} satisfies RouteConfigsTable;
