import { createRouter, createWebHistory } from "vue-router";

import CertificatesView from "../views/CertificatesView.vue";
import CertificateFormView from "../views/CertificateFormView.vue";
import DashboardView from "../views/DashboardView.vue";

const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: "/",
      name: "dashboard",
      component: DashboardView
    },
    {
      path: "/certificates",
      name: "certificates",
      component: CertificatesView
    },
    {
      path: "/certificates/new",
      name: "certificate-create",
      component: CertificateFormView
    },
    {
      path: "/certificates/:id",
      name: "certificate-edit",
      component: CertificateFormView,
      props: true
    }
  ]
});

export default router;
