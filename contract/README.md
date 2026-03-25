# Proof of Attendance dApp  

Đây là một ứng dụng phi tập trung (dApp) được thiết kế nhằm quản lý quy trình điểm danh trong học tập và các sự kiện. Hệ thống vận hành trên blockchain Stellar, đảm bảo tính minh bạch và khả năng lưu trữ dữ liệu không thể chỉnh sửa.  

---

## 1. Giới thiệu  

Ở các hệ thống điểm danh truyền thống, dữ liệu thường được lưu trữ tập trung, nên rất dễ bị can thiệp hoặc gian lận, chẳng hạn như tình trạng điểm danh hộ. Bên cạnh đó, việc kiểm tra lịch sử tham gia thường thiếu minh bạch, gây khó khăn cho quản lý.  

Ứng dụng này sử dụng công nghệ blockchain để ghi lại quá trình điểm danh, đảm bảo dữ liệu luôn bất biến và có thể kiểm chứng một cách công khai.  

---

## 2. Mục tiêu  

- Xây dựng hệ thống điểm danh phi tập trung  
- Triển khai ứng dụng thực tế của smart contract  
- Đảm bảo dữ liệu luôn bảo mật, minh bạch và đáng tin cậy  
- Nghiên cứu và áp dụng công nghệ Stellar và Soroban  

---

## 3. Công nghệ sử dụng  

### Blockchain  
- **Stellar Network** (Testnet)  
- **Soroban Smart Contract**  

### Backend  
- **Rust**  
- **soroban-sdk**  

### Frontend  
- **HTML, CSS, JavaScript**  
- Dễ dàng mở rộng với **Next.js**  

---

## 4. Cách hoạt động  

- Admin thiết lập một session (ví dụ: buổi học hoặc sự kiện).  
- Người dùng kết nối ví của mình và tiến hành check-in.  
- Thông tin check-in được ghi lại trên blockchain.  
- Mỗi người chỉ có thể check-in duy nhất một lần cho một session cụ thể.  

---

## 5. Tính năng chính  

- Tạo session mới.  
- Thực hiện check-in qua ví điện tử.  
- Lưu và truy xuất lịch sử điểm danh trên blockchain.  
- Ngăn chặn tình trạng check-in trùng lặp.  
- Theo dõi số lần tham gia của từng người dùng.  

---

## 6. Kiến trúc hệ thống  

User (Wallet)  
→ Frontend Interface  
→ Stellar SDK  
→ Smart Contract (Soroban)  
→ Stellar Network  

---

## 7. Cấu trúc thư mục  

- **client**: Giao diện người dùng ứng dụng  
- **contract**: Chứa mã nguồn smart contract  

---

## 8. Hướng dẫn chạy  

### Build smart contract  
```bash
cd contract
stellar contract build
```  