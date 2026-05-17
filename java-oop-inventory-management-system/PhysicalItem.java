public class PhysicalItem extends Item {

   private double width;
   private double length;
   private double height;

   public PhysicalItem(String itemName, double itemPrice, int itemQuantity, Provider provider, String type, double width, double length, double height){
      super(itemName, itemPrice, itemQuantity, provider, type);
      this.width = width;
      this.length = length;
      this.height = height;
   }

   // Getters and Setters
   public double getWidth() {
      return width;
   }
   public void setWidth(double width) {
      this.width = width;
   }
   public double getLength() {
      return length;
   }
   public void setLength(double length) {
      this.length = length;
   }
   public double getHeight() {
      return height;
   }
   public void setHeight(double height) {
      this.height = height;
   }

   // Public methods
   @Override
   public double calculateVolumetricWeight(){
      return ((length * width * height) / 5000);
   }

   @Override
   public void updateQuantity(int purchasedQuantity){
      super.itemQuantity -= purchasedQuantity;
   }

   @Override
   public double calculateTotalWorth(){
      return (super.itemPrice * super.itemQuantity);
   }

   @Override
   public String getServiceType(){
      return super.type;
   }

   @Override
   public double calculateService(){
      return super.itemPrice;
   }

   @Override
   public double calculateShippingFee(){
      double volumetricWeight = calculateVolumetricWeight();
      double rate;
      if(volumetricWeight >= 5)      rate = 0.5;
      else if(volumetricWeight >= 2) rate = 0.35;
      else if(volumetricWeight >= 1) rate = 0.25;
      else rate = 0.1;
      return (super.itemPrice * volumetricWeight * rate);
   }

   @Override
   public String displayServiceInfo(){
      return (super.displayServiceInfo() + "\n" + "Width: " + width + ", Length: " + length + ", Height: " + height + "\n");
   }
}
