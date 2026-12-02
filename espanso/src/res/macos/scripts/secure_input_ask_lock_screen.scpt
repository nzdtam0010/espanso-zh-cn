display alert "Espanso 无法自动关闭安全输入（Secure Input）。锁定并重新解锁屏幕通常可以解决此问题，是否尝试？" buttons {"否", "是"} default button "是"
if button returned of result = "否" then
  return "no"
else
  if button returned of result = "是" then
    return "yes"
  end if
end if