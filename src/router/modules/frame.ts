import {frame} from "@/router/enums";

export default {
    path: "/iframe",
    meta: {
        icon: "ri:links-fill",
        title: "menus.pureExternalPage",
        rank: frame
    },
    children: [
        {
            path: "/iframe/embedded",
            meta: {
                title: "menus.pureEmbeddedDoc"
            },
            children: [
                {
                    path: "/iframe/colorhunt",
                    name: "FrameColorHunt",
                    meta: {
                        title: "menus.pureColorHuntDoc",
                        frameSrc: "https://colorhunt.co/",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/uigradients",
                    name: "FrameUiGradients",
                    meta: {
                        title: "menus.pureUiGradients",
                        frameSrc: "https://uigradients.com/",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/ep",
                    name: "FrameEp",
                    meta: {
                        title: "menus.pureEpDoc",
                        frameSrc: "https://element-plus.org/zh-CN/",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/tailwindcss",
                    name: "FrameTailwindcss",
                    meta: {
                        title: "menus.pureTailwindcssDoc",
                        frameSrc: "https://tailwindcss.com/docs/installation",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/vue3",
                    name: "FrameVue",
                    meta: {
                        title: "menus.pureVueDoc",
                        frameSrc: "https://cn.vuejs.org/",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/vite",
                    name: "FrameVite",
                    meta: {
                        title: "menus.pureViteDoc",
                        frameSrc: "https://cn.vitejs.dev/",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/pinia",
                    name: "FramePinia",
                    meta: {
                        title: "menus.purePiniaDoc",
                        frameSrc: "https://pinia.vuejs.org/zh/index.html",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/iframe/vue-router",
                    name: "FrameRouter",
                    meta: {
                        title: "menus.pureRouterDoc",
                        frameSrc: "https://router.vuejs.org/zh/",
                        keepAlive: true,
                        roles: ["admin", "common"]
                    }
                }
            ]
        },
        {
            path: "/iframe/external",
            meta: {
                title: "menus.pureExternalDoc"
            },
            children: [
                {
                    path: "/external",
                    name: "https://pure-admin.cn/",
                    meta: {
                        title: "menus.pureExternalLink",
                        roles: ["admin", "common"]
                    }
                },
                {
                    path: "/pureUtilsLink",
                    name: "https://pure-admin-utils.netlify.app/",
                    meta: {
                        title: "menus.pureUtilsLink",
                        roles: ["admin", "common"]
                    }
                }
            ]
        }
    ]
}satisfies RouteConfigsTable;
