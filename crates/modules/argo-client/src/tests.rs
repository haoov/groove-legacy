//! The one argocd-server the token goes to, and which 401 is Argo CD's.

#[test]
fn a_401_through_the_hub_is_a_refused_login_and_a_502_is_not() {
    let api = |status| groove_kube::Error::Api {
        context: "hub".into(),
        status,
        message: "token is expired".into(),
    };
    let streamed = groove_kube::Error::Refused {
        context: "hub".into(),
        detail: "token is expired".into(),
    };
    assert!(crate::login_refused(&api(401)));
    assert!(crate::login_refused(&streamed));
    assert!(!crate::login_refused(&api(502)));
    let hub = groove_kube::Error::Refused {
        context: "hub".into(),
        detail: "Unauthorized".into(),
    };
    assert!(
        !crate::login_refused(&hub),
        "the hub's own sign-in, not Argo CD's"
    );
}

#[test]
fn the_token_goes_only_to_the_one_argocd_server_and_a_second_labelled_service_stops_it() {
    use crate::only;
    let service = |namespace: &str| groove_kube::Found {
        namespace: namespace.into(),
        name: "argocd-server".into(),
        ports: vec![("https".into(), 443)],
        labels: vec![],
    };
    assert_eq!(only(vec![service("argocd")]).unwrap().namespace, "argocd");
    let planted = only(vec![service("argocd"), service("aaa-team")]).unwrap_err();
    assert!(
        planted
            .message
            .contains("argocd/argocd-server, aaa-team/argocd-server"),
        "{planted}"
    );
    assert!(only(Vec::new()).is_err());
}
