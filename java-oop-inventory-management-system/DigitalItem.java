public class DigitalItem extends Item {
   
   private double diskSpace;

   public DigitalItem(String itemName, double itemPrice, int itemQuantity, Provider provider, String type, double diskSpace) {
      super(itemName, itemPrice, itemQuantity, provider, type);
      this.diskSpace = diskSpace;
   }

   // Getters and Setters
   public double getDiskSpace() {
      return diskSpace;
   }
   public void setDiskSpace(double diskSpace) {
      this.diskSpace = diskSpace;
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

   // Public methods
   @Override
   public double calculateVolumetricWeight(){
      return 0;
   }

   @Override
   public double calculateShippingFee(){
      return 0;
   }

   @Override
   public String displayServiceInfo(){
      return (super.displayServiceInfo() + "\n" + "Disk Space: " + diskSpace + "\n");
   }
}
