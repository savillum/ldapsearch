use ldap3::*;

fn main() {

        let server = "ldap://server:port"; 

        let ldap_conn = LdapConn::new(server);

        let mut ldapcon = match ldap_conn {
            Ok(l) => l,
            Err(r) => panic!("{}", r)
        };

        ldapcon.simple_bind("CN=UserAccount,CN=Users,DC=contoso,DC=local", "Password").unwrap();

        let res = ldapcon.search(
            "DC=contoso,DC=local",
            Scope::Subtree,
            "(objectclass=user)",
            vec!["dn", "cn"]
        ).unwrap();

        let (result_entry_list, ldap_result) = res.success().unwrap();

        for i in result_entry_list {
            println!("{:?}", SearchEntry::construct(i));
        }
    
}
