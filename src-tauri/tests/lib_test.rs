/// 集成测试目录 与src同级
use song_vue_tauri_lib;
use song_vue_tauri_lib::utils::encrypt;

#[test]
fn get_encryption_key() {
    let encryption_key = encrypt::get_encryption_key();
    assert!(encryption_key.is_ok());
    log::info!("{:?}", encryption_key)
}

// 测试
#[test]
fn test() {
    let data = "d9nL7iuLnzEzXtTWdhE_";
    let encrypted = encrypt::encrypt_data(data);
    assert!(encrypted.is_ok());
    let encrypted = encrypted.unwrap();
    println!("Encrypted data: {:?}", encrypted);
    let decrypted = encrypt::decrypt_data(&encrypted);
    assert!(decrypted.is_ok());
    println!("Decrypted data: {:?}", decrypted.unwrap());
}


// 测试加密
#[test]
fn encrypt_data() {
    // 原始数据
    let data = "41349407-7501-4b7d-9ba3-8c1165ef05ef";
    let encrypted = encrypt::encrypt_data(data);
    assert!(encrypted.is_ok());
    let encrypted = encrypted.unwrap();
    println!("Encrypted data: {:?}", encrypted);
}


// 测试解密
#[test]
fn decrypt_data() {
    let encrypted = "G8u+KZ1M8Kjym8hDDGSl5+qUPXxjBRXHkC7VosX6/pFRp1p2sU1hJXBkHAbpIrFyDMrwJrh+4xqajYX2z+VKig==";
    println!("Encrypted data: {:?}", encrypted);
    let decrypted = encrypt::decrypt_data(&encrypted);
    assert!(decrypted.is_ok());
    println!("Decrypted data: {:?}", decrypted.unwrap());
}
