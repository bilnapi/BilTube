//! Tiny native Windows activation dialog, independent of MPV/GPUI initialization.
use super::{wide,Status};use std::{cell::RefCell,ffi::c_void,ptr};
type H=*mut c_void;type L=isize;type U=usize;
const WM_COMMAND:u32=0x111;const WM_CLOSE:u32=0x10;const WM_DESTROY:u32=2;const WM_SETFONT:u32=0x30;
const WS_CHILD:u32=0x40000000;const WS_VISIBLE:u32=0x10000000;const WS_TABSTOP:u32=0x10000;const WS_BORDER:u32=0x800000;const ES_AUTOHSCROLL:u32=0x80;const ES_READONLY:u32=0x800;
const COPY:u16=101;const ACT:u16=102;const CONT:u16=103;const EXIT:u16=104;const BUY:u16=105;
const PAY_COPY:u16=201;const PAY_CLOSE:u16=202;const ZALO_OPEN:u16=203;const ZALO_COPY:u16=204;const WM_PAINT:u32=0x000f;
#[repr(C)]struct WndClass{style:u32,proc:Option<unsafe extern "system" fn(H,u32,U,L)->L>,cls_extra:i32,wnd_extra:i32,instance:H,icon:H,cursor:H,background:H,menu:*const u16,class:*const u16}
#[repr(C)]struct Point{x:i32,y:i32}
#[repr(C)]struct Rect{left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)]struct PaintStruct{hdc:H,erase:i32,paint:Rect,restore:i32,inc_update:i32,reserved:[u8;32]}
#[repr(C)]struct Msg{hwnd:H,msg:u32,wparam:U,lparam:L,time:u32,point:Point,private:u32}
#[link(name="user32")]unsafe extern "system"{
fn RegisterClassW(c:*const WndClass)->u16;fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,inst:H,param:*mut c_void)->H;
fn DefWindowProcW(h:H,msg:u32,w:U,l:L)->L;fn DestroyWindow(h:H)->i32;fn ShowWindow(h:H,cmd:i32)->i32;fn UpdateWindow(h:H)->i32;fn SetForegroundWindow(h:H)->i32;fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->L;fn IsDialogMessageW(h:H,m:*mut Msg)->i32;fn PostQuitMessage(x:i32);fn SendMessageW(h:H,m:u32,w:U,l:L)->L;
fn GetWindowTextW(h:H,b:*mut u16,n:i32)->i32;fn SetFocus(h:H)->H;fn GetSystemMetrics(i:i32)->i32;fn LoadCursorW(inst:H,id:*const u16)->H;fn LoadIconW(inst:H,id:*const u16)->H;fn MessageBoxW(h:H,t:*const u16,title:*const u16,flags:u32)->i32;
fn EnableWindow(h:H,enable:i32)->i32;fn IsWindow(h:H)->i32;
fn BeginPaint(h:H,p:*mut PaintStruct)->H;fn EndPaint(h:H,p:*const PaintStruct)->i32;fn FillRect(hdc:H,r:*const Rect,brush:H)->i32;
fn OpenClipboard(h:H)->i32;fn EmptyClipboard()->i32;fn SetClipboardData(fmt:u32,h:H)->H;fn CloseClipboard()->i32;fn SetWindowTextW(h:H,t:*const u16)->i32;
}
#[link(name="kernel32")]unsafe extern "system"{fn GetModuleHandleW(name:*const u16)->H;fn GlobalAlloc(flags:u32,size:usize)->H;fn GlobalLock(h:H)->H;fn GlobalUnlock(h:H)->i32;fn GlobalFree(h:H)->H;}
#[link(name="gdi32")]unsafe extern "system"{fn GetStockObject(id:i32)->H;}
struct Ui{code:String,key:H,allow:bool,success:bool,manage:bool}
thread_local!{static UI:RefCell<Option<Ui>>=const{RefCell::new(None)};}
fn message(h:H,s:&str){unsafe{MessageBoxW(h,wide(s).as_ptr(),wide("BilTube").as_ptr(),0x40);}}
fn copy(h:H,s:&str)->bool{unsafe{let w=wide(s);if OpenClipboard(h)==0{return false;}let mut ok=false;if EmptyClipboard()!=0{let mem=GlobalAlloc(2,w.len()*2);if !mem.is_null(){let p=GlobalLock(mem);if !p.is_null(){ptr::copy_nonoverlapping(w.as_ptr(),p.cast(),w.len());GlobalUnlock(mem);if !SetClipboardData(13,mem).is_null(){ok=true;}}if !ok{GlobalFree(mem);}}}CloseClipboard();ok}}
unsafe extern "system" fn proc(h:H,msg:u32,w:U,l:L)->L{unsafe{match msg{
 WM_COMMAND=>{let id=(w&0xffff) as u16;match id{
 COPY=>{let c=UI.with(|v|v.borrow().as_ref().unwrap().code.clone());if copy(h,&c){message(h,"Đã sao chép mã máy.");}else{message(h,"Không thể sao chép. Hãy bôi đen mã máy rồi nhấn Ctrl+C.");}0},
 ACT=>{let key=UI.with(|v|v.borrow().as_ref().unwrap().key);let mut text=[0u16;1024];let n=GetWindowTextW(key,text.as_mut_ptr(),1024);let k=String::from_utf16_lossy(&text[..n.max(0) as usize]);if super::activate(&k){UI.with(|v|v.borrow_mut().as_mut().unwrap().success=true);message(h,"Kích hoạt thành công! BilTube dùng vĩnh viễn trên máy này.");DestroyWindow(h);}else{message(h,"Không thể xác thực key. Kiểm tra mã máy, kết nối Internet và thử lại.");}0},
 CONT=>{if super::retry_status().allowed(){UI.with(|v|v.borrow_mut().as_mut().unwrap().success=true);DestroyWindow(h);}else{message(h,"Chưa xác thực được bản quyền. Kiểm tra Internet hoặc nhập key VIP.");}0},
 BUY=>{let code=UI.with(|v|v.borrow().as_ref().map(|s|s.code.clone()));if let Some(code)=code{show_payment(h,&code);}0},
 EXIT=>{DestroyWindow(h);0},_=>DefWindowProcW(h,msg,w,l)}},
 WM_CLOSE=>{DestroyWindow(h);0},WM_DESTROY=>{PostQuitMessage(0);0},_=>DefWindowProcW(h,msg,w,l)}}}
unsafe fn control(parent:H,class:&str,title:&str,style:u32,x:i32,y:i32,w:i32,h:i32,id:u16)->H{unsafe{let c=CreateWindowExW(0,wide(class).as_ptr(),wide(title).as_ptr(),WS_CHILD|WS_VISIBLE|style,x,y,w,h,parent,id as usize as H,GetModuleHandleW(ptr::null()),ptr::null_mut());if !c.is_null(){SendMessageW(c,WM_SETFONT,GetStockObject(17) as usize,1);}c}}
pub fn show(status:Status,manage:bool)->bool{unsafe{
 let code=super::code().unwrap_or_else(||"Không lấy được mã máy".into());let allow=status.allowed();UI.with(|v|*v.borrow_mut()=Some(Ui{code:code.clone(),key:ptr::null_mut(),allow,success:false,manage}));
 let cls=wide("BilTubeLicenseDialogV2");let inst=GetModuleHandleW(ptr::null());let c=WndClass{style:3,proc:Some(proc),cls_extra:0,wnd_extra:0,instance:inst,icon:LoadIconW(inst,1usize as *const u16),cursor:LoadCursorW(ptr::null_mut(),32512usize as *const u16),background:16usize as H,menu:ptr::null(),class:cls.as_ptr()};RegisterClassW(&c);
 let (w,h)=(560,336);let window=CreateWindowExW(0,cls.as_ptr(),wide("BilTube - Bản quyền").as_ptr(),0x00ca0000,(GetSystemMetrics(0)-w)/2,(GetSystemMetrics(1)-h)/2,w,h,ptr::null_mut(),ptr::null_mut(),inst,ptr::null_mut());if window.is_null(){return false;}
 control(window,"STATIC","BilTube • BẢN QUYỀN",0,24,18,500,22,0);
 control(window,"STATIC",&status.label(),0,24,46,500,22,0);
 control(window,"STATIC","Mã máy (gửi cho Tuấn Bil để nhận key vĩnh viễn):",0,24,78,500,20,0);
 control(window,"EDIT",&code,WS_TABSTOP|WS_BORDER|ES_READONLY|ES_AUTOHSCROLL,24,103,355,28,0);
 control(window,"BUTTON","Sao chép mã máy",WS_TABSTOP,388,102,138,30,COPY);
 control(window,"STATIC","Key kích hoạt:",0,24,148,500,20,0);
 let key=control(window,"EDIT","",WS_TABSTOP|WS_BORDER|ES_AUTOHSCROLL,24,171,502,29,0);
 UI.with(|v|v.borrow_mut().as_mut().unwrap().key=key);
 control(window,"STATIC","Key VIP vĩnh viễn theo mã máy. Cần Internet định kỳ.",0,24,211,500,20,0);
 if status==Status::Active {
    control(window,"BUTTON","Đóng",WS_TABSTOP,354,246,172,34,EXIT);
 }else{
    control(window,"BUTTON","Kích hoạt",WS_TABSTOP,24,246,112,34,ACT);
    control(window,"BUTTON","Mua VIP",WS_TABSTOP,144,246,156,34,BUY);
    if (allow||status==Status::NetworkRequired)&&!manage{control(window,"BUTTON","Thử lại",WS_TABSTOP,308,246,106,34,CONT);}
    control(window,"BUTTON",if manage{"Đóng"}else{"Thoát"},WS_TABSTOP,422,246,104,34,EXIT);
 }
 ShowWindow(window,5);UpdateWindow(window);SetForegroundWindow(window);SetFocus(key);
 let mut msg:Msg=std::mem::zeroed();while GetMessageW(&mut msg,ptr::null_mut(),0,0)>0{if IsDialogMessageW(window,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}}
 UI.with(|v|v.borrow_mut().take().is_some_and(|s|s.success))
}}


// A small native payment window works even before the main app is unlocked.
// Drawing black/white modules directly keeps integer scaling and a quiet zone.
struct PaymentUi{reference:String,qr:qrcode::QrCode,zalo_qr:qrcode::QrCode,done:bool}
unsafe fn draw_qr(hdc:H,qr:&qrcode::QrCode,left:i32,top:i32,side:i32){unsafe{
    FillRect(hdc,&Rect{left,top,right:left+side,bottom:top+side},GetStockObject(0));
    let n=qr.width();
    let scale=(side/(n as i32+8)).max(1);
    let offset=(side-n as i32*scale)/2;
    let black=GetStockObject(4);
    for y in 0..n{for x in 0..n{
        if qr[(x,y)]==qrcode::types::Color::Dark{
            let a=left+offset+x as i32*scale;let b=top+offset+y as i32*scale;
            FillRect(hdc,&Rect{left:a,top:b,right:a+scale,bottom:b+scale},black);
        }
    }}
}}
thread_local!{static PAYMENT:RefCell<Option<PaymentUi>>=const{RefCell::new(None)};}
unsafe extern "system" fn payment_proc(h:H,msg:u32,w:U,l:L)->L{unsafe{
 match msg{
    WM_PAINT=>{
        let mut ps:PaintStruct=std::mem::zeroed();
        let hdc=BeginPaint(h,&mut ps);
        if !hdc.is_null(){
            PAYMENT.with(|v|{if let Some(ui)=v.borrow().as_ref(){
                draw_qr(hdc,&ui.qr,72,77,280);
                draw_qr(hdc,&ui.zalo_qr,476,77,280);
            }});
        }
        EndPaint(h,&ps);0
    },
    WM_COMMAND=>{match (w&0xffff) as u16{
        PAY_COPY=>{let c=PAYMENT.with(|v|v.borrow().as_ref().map(|s|s.reference.clone()));
            if let Some(c)=c{if copy(h,&c){message(h,"Đã sao chép nội dung chuyển khoản.");}else{message(h,"Không sao chép được. Chọn nội dung rồi nhấn Ctrl+C.");}}0},
        ZALO_OPEN=>{if open::that_detached(crate::zalo_support::GROUP_URL).is_err(){message(h,"Không mở được trình duyệt. Hãy sao chép link nhóm Zalo.");}0},
        ZALO_COPY=>{if copy(h,crate::zalo_support::GROUP_URL){message(h,"Đã sao chép link nhóm Zalo.");}else{message(h,"Không sao chép được. Chọn link rồi nhấn Ctrl+C.");}0},
        PAY_CLOSE=>{DestroyWindow(h);0},
        _=>DefWindowProcW(h,msg,w,l)}},
    WM_CLOSE=>{DestroyWindow(h);0},
    WM_DESTROY=>{PAYMENT.with(|v|if let Some(s)=v.borrow_mut().as_mut(){s.done=true;});0},
    _=>DefWindowProcW(h,msg,w,l)
 }
}}
fn show_payment(parent:H,machine:&str){unsafe{
    let Some(reference)=super::payment::reference(machine)else{message(parent,"Không lấy được mã máy để tạo VietQR.");return;};
    let Some(payload)=super::payment::payload(machine)else{message(parent,"Không tạo được nội dung VietQR.");return;};
    let Ok(qr)=qrcode::QrCode::new(payload.as_bytes())else{message(parent,"Không tạo được mã QR. Thử lại.");return;};
    let Ok(zalo_qr)=qrcode::QrCode::new(crate::zalo_support::GROUP_URL.as_bytes())else{message(parent,"Không tạo được mã QR nhóm Zalo.");return;};
    PAYMENT.with(|v|*v.borrow_mut()=Some(PaymentUi{reference:reference.clone(),qr,zalo_qr,done:false}));
    let cls=wide("BilTubeVipPaymentV2");let inst=GetModuleHandleW(ptr::null());
    let c=WndClass{style:3,proc:Some(payment_proc),cls_extra:0,wnd_extra:0,instance:inst,icon:LoadIconW(inst,1usize as *const u16),cursor:LoadCursorW(ptr::null_mut(),32512usize as *const u16),background:16usize as H,menu:ptr::null(),class:cls.as_ptr()};
    RegisterClassW(&c);
    let (w,h)=(840,536);
    let window=CreateWindowExW(0,cls.as_ptr(),wide("BilTube - Mua VIP").as_ptr(),0x00c80000,(GetSystemMetrics(0)-w)/2,(GetSystemMetrics(1)-h)/2,w,h,parent,ptr::null_mut(),inst,ptr::null_mut());
    if window.is_null(){PAYMENT.with(|v|{v.borrow_mut().take();});message(parent,"Không mở được cửa sổ VietQR.");return;}
    control(window,"STATIC","QR CHUYỂN KHOẢN • VIP 200.000đ",1,12,10,400,24,0);
    control(window,"STATIC",&format!("MB Bank • {}",super::payment::ACCOUNT_NAME),1,12,34,400,20,0);
    control(window,"STATIC",&format!("STK: {}",super::payment::ACCOUNT),1,12,54,400,20,0);
    control(window,"STATIC","Nội dung chuyển khoản:",0,16,363,400,20,0);
    control(window,"EDIT",&reference,WS_TABSTOP|WS_BORDER|ES_READONLY|ES_AUTOHSCROLL,16,384,285,27,0);
    let copy_btn=control(window,"BUTTON","Sao chép",WS_TABSTOP,309,382,99,30,PAY_COPY);
    control(window,"STATIC","Quét QR, kiểm tra đúng tên người nhận và số tiền.",1,12,419,400,20,0);
    control(window,"STATIC","Sau chuyển khoản, liên hệ Tuấn Bil để nhận key.",1,12,441,400,20,0);
    control(window,"STATIC","QR NHÓM ZALO • BILTUBE HỖ TRỢ",1,420,10,392,24,0);
    control(window,"STATIC","Quét bằng Zalo để tham gia nhóm",1,420,34,392,20,0);
    control(window,"STATIC","Hỗ trợ sử dụng và nhận key VIP",1,420,54,392,20,0);
    control(window,"STATIC","Link nhóm Zalo:",0,428,363,380,20,0);
    control(window,"EDIT",crate::zalo_support::GROUP_URL,WS_TABSTOP|WS_BORDER|ES_READONLY|ES_AUTOHSCROLL,428,384,376,27,0);
    control(window,"BUTTON","Mở nhóm Zalo",WS_TABSTOP,428,418,184,30,ZALO_OPEN);
    control(window,"BUTTON","Sao chép link",WS_TABSTOP,620,418,184,30,ZALO_COPY);
    control(window,"BUTTON","Đóng",WS_TABSTOP,366,463,92,25,PAY_CLOSE);
    EnableWindow(parent,0);ShowWindow(window,5);UpdateWindow(window);SetForegroundWindow(window);SetFocus(copy_btn);
    let mut msg:Msg=std::mem::zeroed();
    loop{
        if PAYMENT.with(|v|v.borrow().as_ref().is_none_or(|s|s.done)){break;}
        let result=GetMessageW(&mut msg,ptr::null_mut(),0,0);
        if result<=0{if result==0{PostQuitMessage(msg.wparam as i32);}break;}
        if IsDialogMessageW(window,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}
    }
    if IsWindow(window)!=0{DestroyWindow(window);}
    PAYMENT.with(|v|{v.borrow_mut().take();});
    if IsWindow(parent)!=0{EnableWindow(parent,1);SetForegroundWindow(parent);}
}}
